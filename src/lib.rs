use chrono::{Duration, Local, NaiveTime, TimeZone};
use eframe::egui;
use egui::{Color32, CornerRadius, Margin, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "android"))]
use std::sync::mpsc;

// --- Palet Warna Moe (Pink - Biru Pastel) ---
const BG_CANVAS: Color32 = Color32::from_rgb(255, 246, 250); // Sakura Milk
const TEXT_MAIN: Color32 = Color32::from_rgb(72, 56, 78); // Plum lembut
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 128, 154);
const PINK_ACCENT: Color32 = Color32::from_rgb(255, 128, 180);
const PINK_SOFT: Color32 = Color32::from_rgb(255, 224, 238);
const BLUE_ACCENT: Color32 = Color32::from_rgb(112, 182, 255);
const BLUE_SOFT: Color32 = Color32::from_rgb(224, 241, 255);
const BORDER_SOFT: Color32 = Color32::from_rgb(243, 206, 226);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoteTheme {
    SakuraMilk,
    Strawberry,
    SkySoda,
    CottonCandy,
    Lavender,
    MintBreeze,
}

impl NoteTheme {
    const ALL: [Self; 6] = [
        Self::SakuraMilk,
        Self::Strawberry,
        Self::SkySoda,
        Self::CottonCandy,
        Self::Lavender,
        Self::MintBreeze,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::SakuraMilk => "Susu Sakura",
            Self::Strawberry => "Stroberi",
            Self::SkySoda => "Soda Langit",
            Self::CottonCandy => "Pink-Biru",
            Self::Lavender => "Lavender",
            Self::MintBreeze => "Mint Sejuk",
        }
    }

    fn fill(self) -> Color32 {
        match self {
            Self::SakuraMilk => Color32::from_rgb(255, 251, 253),
            Self::Strawberry => Color32::from_rgb(255, 233, 243),
            Self::SkySoda => Color32::from_rgb(231, 244, 255),
            Self::CottonCandy => Color32::from_rgb(255, 232, 244),
            Self::Lavender => Color32::from_rgb(243, 234, 255),
            Self::MintBreeze => Color32::from_rgb(232, 250, 246),
        }
    }

    fn secondary_fill(self) -> Option<Color32> {
        match self {
            Self::CottonCandy => Some(Color32::from_rgb(227, 242, 255)),
            _ => None,
        }
    }

    fn border(self) -> Color32 {
        match self {
            Self::SakuraMilk => Color32::from_rgb(244, 208, 226),
            Self::Strawberry => Color32::from_rgb(249, 174, 208),
            Self::SkySoda => Color32::from_rgb(162, 206, 252),
            Self::CottonCandy => Color32::from_rgb(212, 186, 242),
            Self::Lavender => Color32::from_rgb(206, 182, 246),
            Self::MintBreeze => Color32::from_rgb(156, 224, 214),
        }
    }

    fn scrim(self) -> Color32 {
        let c = self.fill();
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 196)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub pinned: bool,
    pub theme: NoteTheme,
    pub image_path: Option<String>,
    pub reminder_enabled: bool,
    pub reminder_hour: u8,
    pub reminder_minute: u8,
    pub reminder_trigger_ms: Option<i64>,
    pub reminder_fired: bool,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FilterMode {
    All,
    Pinned,
    Reminders,
}

pub struct PaperPlanApp {
    notes: Vec<Note>,
    active_note_id: Option<u64>,
    search: String,
    filter: FilterMode,
    show_bg_panel: bool,
    show_reminder_panel: bool,
    confirm_delete: bool,
    toast_banner: Option<String>,
    last_back_ms: i64,
    data_dir: PathBuf,
    textures: HashMap<String, egui::TextureHandle>,
    #[cfg(not(target_os = "android"))]
    pick_rx: mpsc::Receiver<(u64, PathBuf)>,
    #[cfg(not(target_os = "android"))]
    pick_tx: mpsc::Sender<(u64, PathBuf)>,
    #[cfg(target_os = "android")]
    android_app: android_activity::AndroidApp,
    #[cfg(target_os = "android")]
    pending_pick_note_id: Option<u64>,
}

#[cfg(not(target_os = "android"))]
pub fn desktop_main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PaperPlan")
            .with_app_id("paperplan")
            .with_inner_size([440.0, 760.0])
            .with_min_inner_size([340.0, 520.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "PaperPlan",
        options,
        Box::new(|cc| Ok(Box::new(PaperPlanApp::new(cc, None)))),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    let app_clone = app.clone();
    let options = eframe::NativeOptions {
        android_app: Some(app),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let _ = eframe::run_native(
        "PaperPlan",
        options,
        Box::new(move |cc| Ok(Box::new(PaperPlanApp::new(cc, Some(app_clone))))),
    );
}

impl PaperPlanApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        #[cfg(target_os = "android")] android_app: Option<android_activity::AndroidApp>,
        #[cfg(not(target_os = "android"))] _unused: Option<()>,
    ) -> Self {
        apply_moe_style(&cc.egui_ctx);

        #[cfg(target_os = "android")]
        let android_app = android_app.expect("AndroidApp harus tersedia");

        #[cfg(target_os = "android")]
        let data_dir = android_app
            .internal_data_path()
            .unwrap_or_else(|| PathBuf::from("/data/local/tmp/paperplan"));

        #[cfg(not(target_os = "android"))]
        let data_dir = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
            .join("paperplan");

        let _ = std::fs::create_dir_all(&data_dir);
        let notes = load_notes(&data_dir);

        #[cfg(not(target_os = "android"))]
        let (pick_tx, pick_rx) = mpsc::channel();

        let app = Self {
            notes,
            active_note_id: None,
            search: String::new(),
            filter: FilterMode::All,
            show_bg_panel: false,
            show_reminder_panel: false,
            confirm_delete: false,
            toast_banner: None,
            last_back_ms: 0,
            data_dir,
            textures: HashMap::new(),
            #[cfg(not(target_os = "android"))]
            pick_rx,
            #[cfg(not(target_os = "android"))]
            pick_tx,
            #[cfg(target_os = "android")]
            android_app,
            #[cfg(target_os = "android")]
            pending_pick_note_id: None,
        };
        app.save_notes();
        app
    }

    fn save_notes(&self) {
        let path = self.data_dir.join("notes.json");
        if let Ok(json) = serde_json::to_string_pretty(&self.notes) {
            let _ = std::fs::write(path, json);
        }
    }

    fn next_id(&self) -> u64 {
        let max_id = self.notes.iter().map(|n| n.id).max().unwrap_or(0);
        let now = Local::now().timestamp_millis().max(1) as u64;
        (max_id + 1).max(now % 1_000_000_000)
    }

    fn ensure_texture(&mut self, ctx: &egui::Context, path: &str) {
        if self.textures.contains_key(path) {
            return;
        }
        if let Ok(bytes) = std::fs::read(path)
            && let Ok(img) = image::load_from_memory(&bytes)
        {
            let img = if img.width() > 1080 || img.height() > 1080 {
                img.thumbnail(1080, 1080)
            } else {
                img
            };
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let handle = ctx.load_texture(
                format!("paperplan:{path}"),
                color_img,
                egui::TextureOptions::LINEAR,
            );
            self.textures.insert(path.to_string(), handle);
        }
    }

    fn poll_image_pick(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_os = "android"))]
        {
            while let Ok((note_id, src_path)) = self.pick_rx.try_recv() {
                if let Some(dest) = copy_image_to_data_dir(&self.data_dir, note_id, &src_path)
                    && let Some(note) = self.notes.iter_mut().find(|n| n.id == note_id)
                {
                    remove_old_image(&note.image_path);
                    let dest_str = dest.to_string_lossy().to_string();
                    note.image_path = Some(dest_str.clone());
                    note.updated_at = Local::now().timestamp();
                    self.save_notes();
                    self.ensure_texture(ctx, &dest_str);
                }
            }
        }

        #[cfg(target_os = "android")]
        {
            if let Some(note_id) = self.pending_pick_note_id {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                if let Some(res) = android_poll_picked_image(&self.android_app) {
                    self.pending_pick_note_id = None;
                    if !res.is_empty() {
                        if let Some(note) = self.notes.iter_mut().find(|n| n.id == note_id) {
                            remove_old_image(&note.image_path);
                            note.image_path = Some(res.clone());
                            note.updated_at = Local::now().timestamp();
                            self.save_notes();
                        }
                        self.ensure_texture(ctx, &res);
                    }
                }
            }
        }
    }

    fn check_reminders(&mut self, ctx: &egui::Context) {
        let now_ms = Local::now().timestamp_millis();
        let mut any_pending = false;
        let mut changed = false;

        for note in &mut self.notes {
            if note.reminder_enabled && !note.reminder_fired {
                if let Some(trigger_ms) = note.reminder_trigger_ms {
                    if now_ms >= trigger_ms {
                        note.reminder_fired = true;
                        note.reminder_enabled = false;
                        changed = true;

                        let title = if note.title.trim().is_empty() {
                            "Pengingat PaperPlan".to_string()
                        } else {
                            format!("Pengingat: {}", note.title.trim())
                        };
                        #[cfg(not(target_os = "android"))]
                        let body = first_preview_line(&note.body);
                        self.toast_banner = Some(title.clone());

                        #[cfg(not(target_os = "android"))]
                        std::thread::spawn(move || {
                            let _ = notify_rust::Notification::new()
                                .appname("PaperPlan")
                                .summary(&title)
                                .body(&body)
                                .show();
                        });
                    } else {
                        any_pending = true;
                    }
                }
            }
        }

        if changed {
            self.save_notes();
        }
        if any_pending {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }

    fn handle_back_navigation(&mut self, ctx: &egui::Context) {
        let mut want_back = ctx.input(|i| {
            i.key_pressed(egui::Key::BrowserBack) || i.key_pressed(egui::Key::Escape)
        });

        #[cfg(target_os = "android")]
        if android_consume_back_pressed(&self.android_app) {
            want_back = true;
        }

        if want_back {
            let now_ms = Local::now().timestamp_millis();
            if now_ms - self.last_back_ms > 250 {
                self.last_back_ms = now_ms;
                if self.show_bg_panel || self.show_reminder_panel || self.confirm_delete {
                    self.show_bg_panel = false;
                    self.show_reminder_panel = false;
                    self.confirm_delete = false;
                } else if self.active_note_id.is_some() {
                    self.active_note_id = None;
                    self.save_notes();
                } else {
                    #[cfg(target_os = "android")]
                    android_move_app_to_back(&self.android_app);
                }
            }
        }

        #[cfg(target_os = "android")]
        android_set_in_sub_view(
            &self.android_app,
            self.active_note_id.is_some()
                || self.show_bg_panel
                || self.show_reminder_panel
                || self.confirm_delete,
        );
    }
}

impl eframe::App for PaperPlanApp {
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.save_notes();
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_image_pick(&ctx);
        self.check_reminders(&ctx);
        self.handle_back_navigation(&ctx);

        // Preload semua gambar note yang aktif
        let paths: Vec<String> = self
            .notes
            .iter()
            .filter_map(|n| n.image_path.clone())
            .collect();
        for p in paths {
            self.ensure_texture(&ctx, &p);
        }

        #[cfg(target_os = "android")]
        let (insets_px, ppp) = (
            android_get_safe_insets_px(&self.android_app),
            ctx.pixels_per_point().max(1.0),
        );
        #[cfg(not(target_os = "android"))]
        let (insets_px, ppp) = ([0.0_f32; 4], 1.0_f32);

        let vp = ctx.viewport_rect();
        let cr = ctx.content_rect();
        let already_top = (cr.top() - vp.top()).max(0.0);
        let already_bottom = (vp.bottom() - cr.bottom()).max(0.0);
        let already_left = (cr.left() - vp.left()).max(0.0);
        let already_right = (vp.right() - cr.right()).max(0.0);

        let top_inset = (insets_px[0] / ppp).max(already_top);
        let bottom_inset = (insets_px[1] / ppp).max(already_bottom);
        let left_inset = (insets_px[2] / ppp).max(already_left);
        let right_inset = (insets_px[3] / ppp).max(already_right);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(BG_CANVAS))
            .show(ui, |ui| {
                let full = ui.max_rect();
                let safe = Rect::from_min_max(
                    Pos2::new(
                        full.left() + 14.0 + left_inset,
                        full.top() + 10.0 + top_inset,
                    ),
                    Pos2::new(
                        (full.right() - 14.0 - right_inset).max(full.left() + 120.0),
                        (full.bottom() - 10.0 - bottom_inset).max(full.top() + 120.0),
                    ),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(safe), |ui| {
                    ui.set_clip_rect(safe.expand(2.0));

                    if let Some(banner) = self.toast_banner.clone() {
                        egui::Frame::NONE
                            .fill(PINK_SOFT)
                            .stroke(Stroke::new(1.2, PINK_ACCENT))
                            .corner_radius(14)
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    draw_bell_icon(ui, 15.0, PINK_ACCENT);
                                    ui.label(
                                        RichText::new(banner).color(TEXT_MAIN).strong().size(13.5),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if pill_button(
                                                ui,
                                                "Oke!",
                                                BLUE_ACCENT,
                                                Color32::WHITE,
                                            )
                                            .clicked()
                                            {
                                                self.toast_banner = None;
                                            }
                                        },
                                    );
                                });
                            });
                        ui.add_space(8.0);
                    }

                    if let Some(active_id) = self.active_note_id {
                        self.render_editor(ui, active_id);
                    } else {
                        self.render_home(ui);
                    }
                });
            });
    }
}

impl PaperPlanApp {
    fn render_home(&mut self, ui: &mut egui::Ui) {
        // Header minimalis
        ui.horizontal(|ui| {
            draw_paperplane_logo(ui, 26.0);
            ui.add_space(6.0);
            ui.label(
                RichText::new("PaperPlan")
                    .size(22.0)
                    .strong()
                    .color(TEXT_MAIN),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if pill_button(ui, "+ Baru", PINK_ACCENT, Color32::WHITE).clicked() {
                    let id = self.next_id();
                    let now = Local::now();
                    self.notes.insert(
                        0,
                        Note {
                            id,
                            title: String::new(),
                            body: String::new(),
                            pinned: false,
                            theme: NoteTheme::SakuraMilk,
                            image_path: None,
                            reminder_enabled: false,
                            reminder_hour: (now.format("%H").to_string().parse::<u8>().unwrap_or(8) + 1) % 24,
                            reminder_minute: 0,
                            reminder_trigger_ms: None,
                            reminder_fired: false,
                            updated_at: now.timestamp(),
                        },
                    );
                    self.active_note_id = Some(id);
                    self.show_bg_panel = false;
                    self.show_reminder_panel = false;
                    self.confirm_delete = false;
                    self.save_notes();
                }
            });
        });

        ui.add_space(10.0);

        // Search bar tipis
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(Stroke::new(1.0, BORDER_SOFT))
            .corner_radius(16)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Cari:").color(TEXT_MUTED).size(13.0));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .frame(egui::Frame::NONE)
                            .background_color(Color32::TRANSPARENT)
                            .hint_text("ketik judul atau isi catatan...")
                            .desired_width(f32::INFINITY),
                    );
                    if !self.search.is_empty()
                        && ui
                            .add(egui::Button::new(RichText::new("x").color(TEXT_MUTED)).frame(false))
                            .clicked()
                    {
                        self.search.clear();
                    }
                });
            });

        ui.add_space(8.0);

        // Filter pill
        ui.horizontal(|ui| {
            for (mode, label) in [
                (FilterMode::All, "Semua"),
                (FilterMode::Pinned, "Disematkan"),
                (FilterMode::Reminders, "Pengingat"),
            ] {
                let active = self.filter == mode;
                let fill = if active { BLUE_ACCENT } else { BLUE_SOFT };
                let text = if active { Color32::WHITE } else { TEXT_MAIN };
                if pill_button(ui, label, fill, text).clicked() {
                    self.filter = mode;
                }
            }
        });

        ui.add_space(10.0);

        // Urutkan: Pinned di atas, lalu terbaru
        let query = self.search.trim().to_lowercase();
        let mut visible: Vec<Note> = self
            .notes
            .iter()
            .filter(|n| match self.filter {
                FilterMode::All => true,
                FilterMode::Pinned => n.pinned,
                FilterMode::Reminders => n.reminder_enabled,
            })
            .filter(|n| {
                query.is_empty()
                    || n.title.to_lowercase().contains(&query)
                    || n.body.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        visible.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.updated_at.cmp(&a.updated_at))
        });

        let mut open_id: Option<u64> = None;
        let mut toggle_pin_id: Option<u64> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if visible.is_empty() {
                    ui.add_space(50.0);
                    ui.vertical_centered(|ui| {
                        draw_paperplane_logo(ui, 42.0);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Belum ada catatan di sini")
                                .size(15.0)
                                .color(TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new("Tekan \"+ Baru\" di pojok kanan atas")
                                .size(12.5)
                                .color(TEXT_MUTED),
                        );
                    });
                    return;
                }

                for note in &visible {
                    let has_img = note
                        .image_path
                        .as_ref()
                        .is_some_and(|p| self.textures.contains_key(p));

                    let card_scope = ui.scope_builder(
                        egui::UiBuilder::new()
                            .id_salt(("card", note.id))
                            .sense(Sense::click()),
                        |ui| {
                            let bg_slot = ui.painter().add(egui::Shape::Noop);
                            let scrim_slot = ui.painter().add(egui::Shape::Noop);

                            let frame_fill = if has_img || note.theme.secondary_fill().is_some() {
                                Color32::TRANSPARENT
                            } else {
                                note.theme.fill()
                            };
                            let border_color = if note.pinned {
                                PINK_ACCENT
                            } else {
                                note.theme.border()
                            };

                            let frame_resp = egui::Frame::NONE
                                .fill(frame_fill)
                                .stroke(Stroke::new(if note.pinned { 1.6 } else { 1.1 }, border_color))
                                .corner_radius(18)
                                .inner_margin(Margin::same(14))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        let title_text = if note.title.trim().is_empty() {
                                            "Catatan tanpa judul"
                                        } else {
                                            note.title.trim()
                                        };
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(title_text)
                                                    .size(16.0)
                                                    .strong()
                                                    .color(TEXT_MAIN),
                                            )
                                            .selectable(false)
                                            .truncate(),
                                        );

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let pin_fill = if note.pinned {
                                                    PINK_ACCENT
                                                } else {
                                                    Color32::from_rgba_unmultiplied(255, 255, 255, 190)
                                                };
                                                let pin_txt = if note.pinned {
                                                    Color32::WHITE
                                                } else {
                                                    TEXT_MUTED
                                                };
                                                if pill_button(
                                                    ui,
                                                    if note.pinned { "Dipin" } else { "Pin" },
                                                    pin_fill,
                                                    pin_txt,
                                                )
                                                .clicked()
                                                {
                                                    toggle_pin_id = Some(note.id);
                                                }
                                            },
                                        );
                                    });

                                    let preview = note_preview(&note.body);
                                    if !preview.is_empty() {
                                        ui.add_space(4.0);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(preview).size(13.5).color(TEXT_MUTED),
                                            )
                                            .selectable(false),
                                        );
                                    }

                                    if note.reminder_enabled {
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            draw_bell_icon(ui, 13.0, BLUE_ACCENT);
                                            let when_label = format_reminder_badge(note);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(when_label)
                                                        .size(12.0)
                                                        .strong()
                                                        .color(Color32::from_rgb(76, 138, 210)),
                                                )
                                                .selectable(false),
                                            );
                                        });
                                    }
                                });

                            let rect = frame_resp.response.rect;
                            if let Some(img_path) = &note.image_path
                                && let Some(tex) = self.textures.get(img_path)
                            {
                                let uv = cover_uv(rect, tex.resolution_vec2());
                                let bg_shape = egui::epaint::RectShape::filled(
                                    rect,
                                    CornerRadius::same(18),
                                    Color32::WHITE,
                                )
                                .with_texture(tex.id(), uv);
                                ui.painter().set(bg_slot, egui::Shape::Rect(bg_shape));
                                ui.painter().set(
                                    scrim_slot,
                                    egui::Shape::rect_filled(
                                        rect,
                                        CornerRadius::same(18),
                                        note.theme.scrim(),
                                    ),
                                );
                            } else if let Some(sec) = note.theme.secondary_fill() {
                                paint_cotton_candy_slots(
                                    ui,
                                    rect,
                                    18,
                                    note.theme.fill(),
                                    sec,
                                    bg_slot,
                                    scrim_slot,
                                );
                            }
                        },
                    );

                    if card_scope.response.clicked() && toggle_pin_id.is_none() {
                        open_id = Some(note.id);
                    }
                    ui.add_space(10.0);
                }
            });

        if let Some(pin_id) = toggle_pin_id {
            if let Some(n) = self.notes.iter_mut().find(|n| n.id == pin_id) {
                n.pinned = !n.pinned;
                self.save_notes();
            }
        } else if let Some(id) = open_id {
            self.active_note_id = Some(id);
            self.show_bg_panel = false;
            self.show_reminder_panel = false;
            self.confirm_delete = false;
        }
    }

    fn render_editor(&mut self, ui: &mut egui::Ui, note_id: u64) {
        let Some(idx) = self.notes.iter().position(|n| n.id == note_id) else {
            self.active_note_id = None;
            return;
        };

        let mut go_back = false;
        let mut do_delete = false;
        let mut do_pick_img = false;
        let mut do_clear_img = false;
        let mut do_schedule_reminder: Option<(i32, i64, String, String)> = None;
        let mut do_cancel_reminder: Option<i32> = None;
        let mut changed = false;

        {
            let note = &mut self.notes[idx];

            // Bar navigasi editor
            ui.horizontal_wrapped(|ui| {
                if pill_button(ui, "< Kembali", BLUE_SOFT, TEXT_MAIN).clicked() {
                    go_back = true;
                }

                let pin_fill = if note.pinned { PINK_ACCENT } else { PINK_SOFT };
                let pin_txt = if note.pinned { Color32::WHITE } else { TEXT_MAIN };
                if pill_button(
                    ui,
                    if note.pinned { "Dipin" } else { "Pin" },
                    pin_fill,
                    pin_txt,
                )
                .clicked()
                {
                    note.pinned = !note.pinned;
                    changed = true;
                }

                let bg_fill = if self.show_bg_panel { BLUE_ACCENT } else { BLUE_SOFT };
                let bg_txt = if self.show_bg_panel { Color32::WHITE } else { TEXT_MAIN };
                if pill_button(ui, "Latar", bg_fill, bg_txt).clicked() {
                    self.show_bg_panel = !self.show_bg_panel;
                    self.show_reminder_panel = false;
                }

                let rem_active = note.reminder_enabled;
                let rem_fill = if self.show_reminder_panel || rem_active {
                    PINK_ACCENT
                } else {
                    PINK_SOFT
                };
                let rem_txt = if self.show_reminder_panel || rem_active {
                    Color32::WHITE
                } else {
                    TEXT_MAIN
                };
                let rem_label = if rem_active {
                    format!("Jam {:02}:{:02}", note.reminder_hour, note.reminder_minute)
                } else {
                    "Pengingat".to_string()
                };
                if pill_button(ui, &rem_label, rem_fill, rem_txt).clicked() {
                    self.show_reminder_panel = !self.show_reminder_panel;
                    self.show_bg_panel = false;
                }

                if self.confirm_delete {
                    if pill_button(
                        ui,
                        "Yakin Hapus?",
                        Color32::from_rgb(235, 88, 122),
                        Color32::WHITE,
                    )
                    .clicked()
                    {
                        do_delete = true;
                    }
                } else if pill_button(
                    ui,
                    "Hapus",
                    Color32::from_rgb(255, 228, 235),
                    Color32::from_rgb(195, 65, 102),
                )
                .clicked()
                {
                    self.confirm_delete = true;
                }
            });

            ui.add_space(8.0);

            // Panel Latar & Gambar
            if self.show_bg_panel {
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.1, BORDER_SOFT))
                    .corner_radius(16)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.label(RichText::new("Pilih Latar Catatan").strong().color(TEXT_MAIN));
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for theme in NoteTheme::ALL {
                                let selected = note.theme == theme;
                                let btn = egui::Button::new(
                                    RichText::new(theme.label()).size(12.5).color(TEXT_MAIN),
                                )
                                .fill(theme.fill())
                                .stroke(Stroke::new(
                                    if selected { 2.0 } else { 1.0 },
                                    if selected { PINK_ACCENT } else { theme.border() },
                                ))
                                .corner_radius(12);
                                if ui.add(btn).clicked() {
                                    note.theme = theme;
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            if pill_button(ui, "Pilih Gambar Latar", BLUE_ACCENT, Color32::WHITE)
                                .clicked()
                            {
                                do_pick_img = true;
                            }
                            if note.image_path.is_some()
                                && pill_button(ui, "Hapus Gambar", PINK_SOFT, TEXT_MAIN).clicked()
                            {
                                do_clear_img = true;
                            }
                        });
                    });
                ui.add_space(8.0);
            }

            // Panel Pengingat Jam
            if self.show_reminder_panel {
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.1, BORDER_SOFT))
                    .corner_radius(16)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Ingatkan Catatan Pada Pukul")
                                .strong()
                                .color(TEXT_MAIN),
                        );
                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            if pill_button(ui, "-", PINK_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_hour = (note.reminder_hour + 23) % 24;
                            }
                            ui.label(
                                RichText::new(format!("{:02}", note.reminder_hour))
                                    .size(22.0)
                                    .strong()
                                    .color(TEXT_MAIN),
                            );
                            if pill_button(ui, "+", PINK_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_hour = (note.reminder_hour + 1) % 24;
                            }

                            ui.label(RichText::new(":").size(22.0).strong().color(TEXT_MUTED));

                            if pill_button(ui, "-", BLUE_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_minute = (note.reminder_minute + 59) % 60;
                            }
                            ui.label(
                                RichText::new(format!("{:02}", note.reminder_minute))
                                    .size(22.0)
                                    .strong()
                                    .color(TEXT_MAIN),
                            );
                            if pill_button(ui, "+", BLUE_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_minute = (note.reminder_minute + 1) % 60;
                            }
                        });

                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if pill_button(ui, "+1m (Tes)", BLUE_SOFT, TEXT_MAIN).clicked() {
                                let t = Local::now() + Duration::minutes(1);
                                note.reminder_hour = t.format("%H").to_string().parse().unwrap_or(8);
                                note.reminder_minute =
                                    t.format("%M").to_string().parse().unwrap_or(0);
                            }
                            if pill_button(ui, "+15m", BLUE_SOFT, TEXT_MAIN).clicked() {
                                let t = Local::now() + Duration::minutes(15);
                                note.reminder_hour = t.format("%H").to_string().parse().unwrap_or(8);
                                note.reminder_minute =
                                    t.format("%M").to_string().parse().unwrap_or(0);
                            }
                            if pill_button(ui, "+1 Jam", BLUE_SOFT, TEXT_MAIN).clicked() {
                                let t = Local::now() + Duration::hours(1);
                                note.reminder_hour = t.format("%H").to_string().parse().unwrap_or(8);
                                note.reminder_minute =
                                    t.format("%M").to_string().parse().unwrap_or(0);
                            }
                            if pill_button(ui, "08:00", PINK_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_hour = 8;
                                note.reminder_minute = 0;
                            }
                            if pill_button(ui, "20:00", PINK_SOFT, TEXT_MAIN).clicked() {
                                note.reminder_hour = 20;
                                note.reminder_minute = 0;
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if pill_button(ui, "Pasang Pengingat", PINK_ACCENT, Color32::WHITE)
                                .clicked()
                            {
                                let trigger_ms = next_trigger_millis(
                                    note.reminder_hour,
                                    note.reminder_minute,
                                );
                                note.reminder_enabled = true;
                                note.reminder_fired = false;
                                note.reminder_trigger_ms = Some(trigger_ms);
                                changed = true;
                                let t = if note.title.trim().is_empty() {
                                    "Pengingat PaperPlan".to_string()
                                } else {
                                    note.title.trim().to_string()
                                };
                                let b = first_preview_line(&note.body);
                                do_schedule_reminder =
                                    Some(((note.id & 0x7FFF_FFFF) as i32, trigger_ms, t, b));
                                self.show_reminder_panel = false;
                            }

                            if note.reminder_enabled
                                && pill_button(ui, "Matikan", BLUE_SOFT, TEXT_MAIN).clicked()
                            {
                                note.reminder_enabled = false;
                                note.reminder_trigger_ms = None;
                                changed = true;
                                do_cancel_reminder = Some((note.id & 0x7FFF_FFFF) as i32);
                                self.show_reminder_panel = false;
                            }
                        });
                    });
                ui.add_space(8.0);
            }

            // Kertas Editor Catatan
            let has_img = note
                .image_path
                .as_ref()
                .is_some_and(|p| self.textures.contains_key(p));

            let bg_slot = ui.painter().add(egui::Shape::Noop);
            let scrim_slot = ui.painter().add(egui::Shape::Noop);

            let editor_fill = if has_img || note.theme.secondary_fill().is_some() {
                Color32::TRANSPARENT
            } else {
                note.theme.fill()
            };

            let editor_resp = egui::Frame::NONE
                .fill(editor_fill)
                .stroke(Stroke::new(1.2, note.theme.border()))
                .corner_radius(20)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.set_min_height(ui.available_height().max(120.0));

                    let title_res = ui.add(
                        egui::TextEdit::singleline(&mut note.title)
                            .font(egui::FontId::proportional(20.0))
                            .text_color(TEXT_MAIN)
                            .frame(egui::Frame::NONE)
                            .background_color(Color32::TRANSPARENT)
                            .hint_text("Judul catatan...")
                            .desired_width(f32::INFINITY),
                    );
                    if title_res.changed() {
                        note.updated_at = Local::now().timestamp();
                        changed = true;
                    }

                    ui.add_space(6.0);
                    let line_rect = ui.available_rect_before_wrap();
                    let sep_y = line_rect.top();
                    ui.painter().line_segment(
                        [
                            Pos2::new(line_rect.left(), sep_y),
                            Pos2::new(line_rect.right(), sep_y),
                        ],
                        Stroke::new(1.0, BORDER_SOFT),
                    );
                    ui.add_space(8.0);

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let body_res = ui.add(
                                egui::TextEdit::multiline(&mut note.body)
                                    .font(egui::FontId::proportional(15.0))
                                    .text_color(TEXT_MAIN)
                                    .frame(egui::Frame::NONE)
                                    .background_color(Color32::TRANSPARENT)
                                    .hint_text("Tulis catatanmu di sini...")
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(8),
                            );
                            if body_res.changed() {
                                note.updated_at = Local::now().timestamp();
                                changed = true;
                            }
                        });
                });

            let rect = editor_resp.response.rect;
            if let Some(img_path) = &note.image_path
                && let Some(tex) = self.textures.get(img_path)
            {
                let uv = cover_uv(rect, tex.resolution_vec2());
                let bg_shape = egui::epaint::RectShape::filled(
                    rect,
                    CornerRadius::same(20),
                    Color32::WHITE,
                )
                .with_texture(tex.id(), uv);
                ui.painter().set(bg_slot, egui::Shape::Rect(bg_shape));
                ui.painter().set(
                    scrim_slot,
                    egui::Shape::rect_filled(rect, CornerRadius::same(20), note.theme.scrim()),
                );
            } else if let Some(sec) = note.theme.secondary_fill() {
                paint_cotton_candy_slots(
                    ui,
                    rect,
                    20,
                    note.theme.fill(),
                    sec,
                    bg_slot,
                    scrim_slot,
                );
            }
        }

        if do_clear_img {
            if let Some(note) = self.notes.get_mut(idx) {
                remove_old_image(&note.image_path);
                note.image_path = None;
                changed = true;
            }
        }

        if do_pick_img {
            #[cfg(not(target_os = "android"))]
            {
                let tx = self.pick_tx.clone();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let picked = rfd::FileDialog::new()
                        .set_title("Pilih Gambar Latar Note")
                        .add_filter("Gambar", &["png", "jpg", "jpeg", "webp"])
                        .pick_file();
                    if let Some(path) = picked {
                        let _ = tx.send((note_id, path));
                        ctx.request_repaint();
                    }
                });
            }
            #[cfg(target_os = "android")]
            {
                self.pending_pick_note_id = Some(note_id);
                android_open_image_picker(&self.android_app);
            }
        }

        if let Some((notif_id, trigger_ms, title, body)) = do_schedule_reminder {
            #[cfg(target_os = "android")]
            android_schedule_reminder(&self.android_app, notif_id, trigger_ms, &title, &body);
            #[cfg(not(target_os = "android"))]
            let _ = (notif_id, trigger_ms, title, body);
        }

        if let Some(notif_id) = do_cancel_reminder {
            #[cfg(target_os = "android")]
            android_cancel_reminder(&self.android_app, notif_id);
            #[cfg(not(target_os = "android"))]
            let _ = notif_id;
        }

        if do_delete {
            let removed = self.notes.remove(idx);
            remove_old_image(&removed.image_path);
            #[cfg(target_os = "android")]
            android_cancel_reminder(&self.android_app, (removed.id & 0x7FFF_FFFF) as i32);
            self.active_note_id = None;
            self.confirm_delete = false;
            self.save_notes();
            return;
        }

        if changed {
            self.save_notes();
        }
        if go_back {
            self.active_note_id = None;
            self.confirm_delete = false;
        }
    }
}

// --- Helper UI & Gambar ---
fn apply_moe_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = Color32::WHITE;
    visuals.widgets.inactive.bg_fill = PINK_SOFT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(255, 204, 226);
    visuals.widgets.active.bg_fill = PINK_ACCENT;
    visuals.selection.bg_fill = Color32::from_rgb(198, 226, 255);
    visuals.selection.stroke = Stroke::new(1.0, BLUE_ACCENT);
    ctx.set_visuals(visuals);
}

fn pill_button(
    ui: &mut egui::Ui,
    label: &str,
    fill: Color32,
    text_color: Color32,
) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(13.0).strong().color(text_color))
            .fill(fill)
            .stroke(Stroke::NONE)
            .corner_radius(14)
            .min_size(Vec2::new(0.0, 30.0)),
    )
}

fn paint_cotton_candy_slots(
    ui: &egui::Ui,
    rect: Rect,
    cr: u8,
    top_color: Color32,
    bottom_color: Color32,
    bg_slot: egui::layers::ShapeIdx,
    scrim_slot: egui::layers::ShapeIdx,
) {
    ui.painter().set(
        bg_slot,
        egui::Shape::rect_filled(rect, CornerRadius::same(cr), top_color),
    );
    let inner = rect.shrink(4.0);
    if inner.height() > 16.0 {
        let bottom_rect = Rect::from_min_max(
            Pos2::new(inner.left(), inner.center().y - 4.0),
            inner.max,
        );
        ui.painter().set(
            scrim_slot,
            egui::Shape::rect_filled(
                bottom_rect,
                CornerRadius::same(cr.saturating_sub(4)),
                bottom_color,
            ),
        );
    }
}

fn cover_uv(rect: Rect, tex_size: Vec2) -> Rect {
    let card_aspect = rect.width() / rect.height().max(1.0);
    let tex_aspect = tex_size.x / tex_size.y.max(1.0);
    if tex_aspect > card_aspect {
        let w = (card_aspect / tex_aspect).clamp(0.01, 1.0);
        let x0 = (1.0 - w) * 0.5;
        Rect::from_min_max(Pos2::new(x0, 0.0), Pos2::new(x0 + w, 1.0))
    } else {
        let h = (tex_aspect / card_aspect).clamp(0.01, 1.0);
        let y0 = (1.0 - h) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, y0), Pos2::new(1.0, y0 + h))
    }
}

fn draw_paperplane_logo(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.45;
    p.circle_filled(c, r, PINK_SOFT);
    let tip = Pos2::new(c.x + r * 0.55, c.y - r * 0.45);
    let top_wing = Pos2::new(c.x - r * 0.55, c.y - r * 0.1);
    let mid = Pos2::new(c.x - r * 0.05, c.y + r * 0.12);
    let bot_wing = Pos2::new(c.x + r * 0.15, c.y + r * 0.52);
    p.add(egui::Shape::convex_polygon(
        vec![tip, top_wing, mid],
        PINK_ACCENT,
        Stroke::NONE,
    ));
    p.add(egui::Shape::convex_polygon(
        vec![tip, mid, bot_wing],
        BLUE_ACCENT,
        Stroke::NONE,
    ));
}

fn draw_bell_icon(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let r = size * 0.34;
    p.circle_filled(Pos2::new(c.x, c.y - r * 0.15), r, color);
    p.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, c.y + r * 0.45), Vec2::new(r * 2.3, r * 0.55)),
        CornerRadius::same(2),
        color,
    );
    p.circle_filled(Pos2::new(c.x, c.y + r * 0.95), r * 0.35, color);
}

// --- Helper Waktu & Penyimpanan ---
fn next_trigger_millis(hour: u8, minute: u8) -> i64 {
    let now = Local::now();
    let time = NaiveTime::from_hms_opt(hour as u32, minute as u32, 0).unwrap_or_default();
    let today_naive = now.date_naive().and_time(time);
    let mut target = Local
        .from_local_datetime(&today_naive)
        .earliest()
        .unwrap_or(now);
    if target <= now {
        target += Duration::days(1);
    }
    target.timestamp_millis()
}

fn format_reminder_badge(note: &Note) -> String {
    let time_str = format!("{:02}:{:02}", note.reminder_hour, note.reminder_minute);
    if let Some(ms) = note.reminder_trigger_ms
        && let Some(dt) = Local.timestamp_millis_opt(ms).single()
    {
        if dt.date_naive() > Local::now().date_naive() {
            return format!("Besok {time_str}");
        }
        return format!("Hari ini {time_str}");
    }
    time_str
}

fn note_preview(body: &str) -> String {
    let lines: Vec<&str> = body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(2)
        .collect();
    let joined = lines.join(" • ");
    if joined.chars().count() > 95 {
        let cut: String = joined.chars().take(92).collect();
        format!("{cut}...")
    } else {
        joined
    }
}

fn first_preview_line(body: &str) -> String {
    let first = body.lines().map(str::trim).find(|l| !l.is_empty());
    match first {
        Some(line) => {
            if line.chars().count() > 70 {
                let cut: String = line.chars().take(67).collect();
                format!("{cut}...")
            } else {
                line.to_string()
            }
        }
        None => "Waktunya membuka catatanmu!".to_string(),
    }
}

fn load_notes(data_dir: &Path) -> Vec<Note> {
    let path = data_dir.join("notes.json");
    if let Ok(raw) = std::fs::read_to_string(path)
        && let Ok(parsed) = serde_json::from_str::<Vec<Note>>(&raw)
    {
        return parsed;
    }

    let now = Local::now().timestamp();
    vec![
        Note {
            id: 1,
            title: "Selamat datang di PaperPlan".into(),
            body: "Catatan ini di-pin supaya selalu di atas.\nKlik kartu untuk mengedit, ganti warna latar, atau tambahkan gambar!".into(),
            pinned: true,
            theme: NoteTheme::CottonCandy,
            image_path: None,
            reminder_enabled: false,
            reminder_hour: 9,
            reminder_minute: 0,
            reminder_trigger_ms: None,
            reminder_fired: false,
            updated_at: now,
        },
        Note {
            id: 2,
            title: "Ide hari ini".into(),
            body: "Coba fitur Pengingat di dalam editor dengan tombol +1m (Tes) untuk melihat notifikasinya muncul!".into(),
            pinned: false,
            theme: NoteTheme::SkySoda,
            image_path: None,
            reminder_enabled: false,
            reminder_hour: 20,
            reminder_minute: 0,
            reminder_trigger_ms: None,
            reminder_fired: false,
            updated_at: now - 10,
        },
    ]
}

fn remove_old_image(path: &Option<String>) {
    if let Some(p) = path {
        let _ = std::fs::remove_file(p);
    }
}

#[cfg(not(target_os = "android"))]
fn copy_image_to_data_dir(data_dir: &Path, note_id: u64, src: &Path) -> Option<PathBuf> {
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("img");
    let ts = Local::now().timestamp_millis();
    let dest = data_dir.join(format!("bg_{note_id}_{ts}.{ext}"));
    std::fs::copy(src, &dest).ok()?;
    Some(dest)
}

// --- Jembatan JNI untuk Android ---
#[cfg(target_os = "android")]
fn android_get_safe_insets_px(app: &android_activity::AndroidApp) -> [f32; 4] {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    vm.attach_current_thread(|env| -> jni::errors::Result<[f32; 4]> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let val = env.call_method(
            &*activity,
            jni::jni_str!("getSafeInsetsPacked"),
            jni::jni_sig!("()J"),
            &[],
        )?;
        let packed = match val {
            jni::objects::JValueOwned::Long(v) => v as u64,
            _ => 0,
        };
        let top = ((packed >> 48) & 0xFFFF) as f32;
        let bottom = ((packed >> 32) & 0xFFFF) as f32;
        let left = ((packed >> 16) & 0xFFFF) as f32;
        let right = (packed & 0xFFFF) as f32;
        Ok([top, bottom, left, right])
    })
    .unwrap_or([0.0; 4])
}

#[cfg(target_os = "android")]
fn android_set_in_sub_view(app: &android_activity::AndroidApp, active: bool) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("setInSubView"),
            jni::jni_sig!("(I)V"),
            &[jni::objects::JValue::Int(if active { 1 } else { 0 })],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_consume_back_pressed(app: &android_activity::AndroidApp) -> bool {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    vm.attach_current_thread(|env| -> jni::errors::Result<bool> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let val = env.call_method(
            &*activity,
            jni::jni_str!("consumeBackPressed"),
            jni::jni_sig!("()I"),
            &[],
        )?;
        Ok(matches!(val, jni::objects::JValueOwned::Int(v) if v != 0))
    })
    .unwrap_or(false)
}

#[cfg(target_os = "android")]
fn android_move_app_to_back(app: &android_activity::AndroidApp) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("moveAppToBack"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_open_image_picker(app: &android_activity::AndroidApp) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("openImagePicker"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_poll_picked_image(app: &android_activity::AndroidApp) -> Option<String> {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    vm.attach_current_thread(|env| -> jni::errors::Result<Option<String>> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let val = env.call_method(
            &*activity,
            jni::jni_str!("pollPickedImage"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?;
        let obj = val.l()?;
        if obj.is_null() {
            return Ok(None);
        }
        let jstr = unsafe { jni::objects::JString::from_raw(env, obj.into_raw()) };
        let s = jstr.try_to_string(env)?;
        Ok(Some(s))
    })
    .ok()
    .flatten()
}

#[cfg(target_os = "android")]
fn android_schedule_reminder(
    app: &android_activity::AndroidApp,
    id: i32,
    trigger_ms: i64,
    title: &str,
    body: &str,
) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        let j_title = env.new_string(title)?;
        let j_body = env.new_string(body)?;
        env.call_method(
            &*activity,
            jni::jni_str!("scheduleReminder"),
            jni::jni_sig!("(IJLjava/lang/String;Ljava/lang/String;)V"),
            &[
                jni::objects::JValue::Int(id),
                jni::objects::JValue::Long(trigger_ms),
                jni::objects::JValue::Object(&j_title),
                jni::objects::JValue::Object(&j_body),
            ],
        )?;
        Ok(())
    });
}

#[cfg(target_os = "android")]
fn android_cancel_reminder(app: &android_activity::AndroidApp, id: i32) {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let act_ptr = app.activity_as_ptr();
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let activity = std::mem::ManuallyDrop::new(unsafe {
            jni::objects::JObject::from_raw(env, act_ptr.cast())
        });
        env.call_method(
            &*activity,
            jni::jni_str!("cancelReminder"),
            jni::jni_sig!("(I)V"),
            &[jni::objects::JValue::Int(id)],
        )?;
        Ok(())
    });
}
