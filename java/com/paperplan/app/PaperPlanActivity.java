package com.paperplan.app;

import android.app.AlarmManager;
import android.app.NativeActivity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;

public class PaperPlanActivity extends NativeActivity {
    private static final int REQ_PICK_IMAGE = 1001;
    private static final int REQ_NOTIF_PERM = 2001;
    private static final String CHANNEL_ID = "paperplan_reminders";

    private String pickedResult = null;
    private int insetTop = 0;
    private int insetBottom = 0;
    private int insetLeft = 0;
    private int insetRight = 0;
    private volatile boolean inSubView = false;
    private boolean backPending = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applySystemBarAppearance();
        setupInsetsListener();
        createNotificationChannel(this);
        if (Build.VERSION.SDK_INT >= 33) {
            if (checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                    != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(
                        new String[]{"android.permission.POST_NOTIFICATIONS"},
                        REQ_NOTIF_PERM
                );
            }
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        applySystemBarAppearance();
        refreshInsets();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            applySystemBarAppearance();
            refreshInsets();
        }
    }

    private void applySystemBarAppearance() {
        Window w = getWindow();
        if (w == null) return;
        w.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        w.clearFlags(WindowManager.LayoutParams.FLAG_TRANSLUCENT_STATUS
                | WindowManager.LayoutParams.FLAG_TRANSLUCENT_NAVIGATION);
        w.setStatusBarColor(0xFFFFF6FA);
        w.setNavigationBarColor(0xFFFFF6FA);

        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams lp = w.getAttributes();
            lp.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            w.setAttributes(lp);
        }

        View decor = w.getDecorView();
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController ctrl = w.getInsetsController();
            if (ctrl != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                ctrl.setSystemBarsAppearance(mask, mask);
            }
        } else if (Build.VERSION.SDK_INT >= 23) {
            int flags = decor.getSystemUiVisibility();
            flags |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            if (Build.VERSION.SDK_INT >= 26) {
                flags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            }
            decor.setSystemUiVisibility(flags);
        }
    }

    private void setupInsetsListener() {
        Window w = getWindow();
        if (w == null) return;
        final View decor = w.getDecorView();
        decor.setOnApplyWindowInsetsListener((v, insets) -> {
            updateInsetsFrom(insets);
            return v.onApplyWindowInsets(insets);
        });
        decor.post(() -> {
            decor.requestApplyInsets();
            updateInsetsFrom(decor.getRootWindowInsets());
        });
    }

    private void refreshInsets() {
        Window w = getWindow();
        if (w == null) return;
        View decor = w.getDecorView();
        if (decor != null) {
            updateInsetsFrom(decor.getRootWindowInsets());
        }
    }

    private void updateInsetsFrom(WindowInsets insets) {
        if (insets == null) return;
        int top, bottom, left, right;
        if (Build.VERSION.SDK_INT >= 30) {
            android.graphics.Insets ins = insets.getInsets(
                    WindowInsets.Type.systemBars()
                            | WindowInsets.Type.displayCutout()
                            | WindowInsets.Type.ime()
            );
            top = ins.top;
            bottom = ins.bottom;
            left = ins.left;
            right = ins.right;
        } else {
            top = insets.getSystemWindowInsetTop();
            bottom = insets.getSystemWindowInsetBottom();
            left = insets.getSystemWindowInsetLeft();
            right = insets.getSystemWindowInsetRight();
        }
        synchronized (this) {
            insetTop = top;
            insetBottom = bottom;
            insetLeft = left;
            insetRight = right;
        }
    }

    public long getSafeInsetsPacked() {
        refreshInsets();
        synchronized (this) {
            int top = insetTop;
            if (top == 0) {
                int resId = getResources().getIdentifier("status_bar_height", "dimen", "android");
                if (resId > 0) {
                    top = getResources().getDimensionPixelSize(resId);
                }
            }
            long t = Math.max(0, Math.min(0xFFFF, top));
            long b = Math.max(0, Math.min(0xFFFF, insetBottom));
            long l = Math.max(0, Math.min(0xFFFF, insetLeft));
            long r = Math.max(0, Math.min(0xFFFF, insetRight));
            return (t << 48) | (b << 32) | (l << 16) | r;
        }
    }

    public void setInSubView(int active) {
        inSubView = (active != 0);
    }

    public synchronized int consumeBackPressed() {
        int v = backPending ? 1 : 0;
        backPending = false;
        return v;
    }

    public void moveAppToBack() {
        runOnUiThread(() -> moveTaskToBack(true));
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (inSubView) {
            synchronized (this) {
                backPending = true;
            }
            return;
        }
        moveTaskToBack(true);
    }

    public void openImagePicker() {
        synchronized (this) {
            pickedResult = null;
        }
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType("image/*");
            startActivityForResult(intent, REQ_PICK_IMAGE);
        });
    }

    public synchronized String pollPickedImage() {
        String res = pickedResult;
        pickedResult = null;
        return res;
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQ_PICK_IMAGE) return;

        if (resultCode != RESULT_OK || data == null || data.getData() == null) {
            synchronized (this) {
                pickedResult = "";
            }
            return;
        }

        final Uri uri = data.getData();
        new Thread(() -> {
            String savedPath = "";
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in != null) {
                    File outFile = new File(getFilesDir(), "bg_" + System.currentTimeMillis() + ".img");
                    try (FileOutputStream out = new FileOutputStream(outFile)) {
                        byte[] buf = new byte[8192];
                        int len;
                        while ((len = in.read(buf)) > 0) {
                            out.write(buf, 0, len);
                        }
                    }
                    savedPath = outFile.getAbsolutePath();
                }
            } catch (Exception ignored) {
                savedPath = "";
            }
            synchronized (PaperPlanActivity.this) {
                pickedResult = savedPath;
            }
        }).start();
    }

    public void scheduleReminder(int id, long triggerAtMillis, String title, String body) {
        createNotificationChannel(this);
        Intent intent = new Intent(this, ReminderReceiver.class);
        intent.putExtra("id", id);
        intent.putExtra("title", title);
        intent.putExtra("body", body);

        PendingIntent pi = PendingIntent.getBroadcast(
                this, id, intent,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
        );

        AlarmManager am = (AlarmManager) getSystemService(ALARM_SERVICE);
        if (am != null) {
            if (Build.VERSION.SDK_INT >= 31 && !am.canScheduleExactAlarms()) {
                am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            } else if (Build.VERSION.SDK_INT >= 23) {
                am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            } else {
                am.set(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            }
        }
    }

    public void cancelReminder(int id) {
        Intent intent = new Intent(this, ReminderReceiver.class);
        PendingIntent pi = PendingIntent.getBroadcast(
                this, id, intent,
                PendingIntent.FLAG_NO_CREATE | PendingIntent.FLAG_IMMUTABLE
        );
        AlarmManager am = (AlarmManager) getSystemService(ALARM_SERVICE);
        if (pi != null && am != null) {
            am.cancel(pi);
            pi.cancel();
        }
    }

    private static void createNotificationChannel(Context ctx) {
        if (Build.VERSION.SDK_INT >= 26) {
            NotificationManager nm =
                    (NotificationManager) ctx.getSystemService(Context.NOTIFICATION_SERVICE);
            if (nm != null) {
                NotificationChannel ch = new NotificationChannel(
                        CHANNEL_ID,
                        "Pengingat PaperPlan",
                        NotificationManager.IMPORTANCE_HIGH
                );
                ch.setDescription("Notifikasi jadwal pengingat catatan PaperPlan");
                nm.createNotificationChannel(ch);
            }
        }
    }

    public static class ReminderReceiver extends BroadcastReceiver {
        @Override
        public void onReceive(Context context, Intent intent) {
            createNotificationChannel(context);
            int id = intent.getIntExtra("id", 1);
            String title = intent.getStringExtra("title");
            String body = intent.getStringExtra("body");
            if (title == null || title.isEmpty()) title = "Pengingat PaperPlan";
            if (body == null || body.isEmpty()) body = "Waktunya membuka catatanmu!";

            Intent launch = new Intent(context, PaperPlanActivity.class);
            launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP);
            PendingIntent openApp = PendingIntent.getActivity(
                    context, id, launch,
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
            );

            Notification.Builder builder = (Build.VERSION.SDK_INT >= 26)
                    ? new Notification.Builder(context, CHANNEL_ID)
                    : new Notification.Builder(context);

            Notification notif = builder
                    .setSmallIcon(android.R.drawable.ic_popup_reminder)
                    .setContentTitle(title)
                    .setContentText(body)
                    .setAutoCancel(true)
                    .setContentIntent(openApp)
                    .build();

            NotificationManager nm =
                    (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
            if (nm != null) {
                try {
                    nm.notify(id, notif);
                } catch (SecurityException ignored) {
                }
            }
        }
    }
}
