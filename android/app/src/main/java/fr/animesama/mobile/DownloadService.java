package fr.animesama.mobile;

import android.app.*;
import android.content.*;
import android.os.*;
import android.widget.Toast;
import androidx.core.app.NotificationCompat;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.*;
import org.json.JSONObject;

/** One foreground owner for the process-wide Rust queue. Polling is serialized with commands. */
public final class DownloadService extends Service {
    private static final String CHANNEL = "episodes";
    private static final int NOTICE = 42;
    static volatile JSONObject state = new JSONObject();
    private final ScheduledExecutorService io = Executors.newSingleThreadScheduledExecutor();
    private final Handler main = new Handler(Looper.getMainLooper());
    private PowerManager.WakeLock wake;
    private int latest;
    private boolean closed;
    private volatile ScheduledFuture<?> next;

    static void send(Context context, String request) {
        Intent intent = new Intent(context, DownloadService.class).putExtra("request", request);
        if (Build.VERSION.SDK_INT >= 26) context.startForegroundService(intent);
        else context.startService(intent);
    }
    private PendingIntent action(String op, long id) {
        Intent intent = new Intent(this, DownloadService.class).setAction(op)
            .putExtra("request", Api.json("transfer","command",op,"id",id));
        return PendingIntent.getService(this, (int)id, intent,
            PendingIntent.FLAG_IMMUTABLE | PendingIntent.FLAG_UPDATE_CURRENT);
    }
    private Notification notice(JSONObject s) {
        NotificationCompat.Builder b = new NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentTitle(s.optString("name", "Anime-Sama"))
            .setContentIntent(PendingIntent.getActivity(this, 0, new Intent(this,MainActivity.class),
                PendingIntent.FLAG_IMMUTABLE))
            .setOnlyAlertOnce(true).setOngoing(true);
        long id = s.optLong("id");
        if (id == 0) return b.setContentText("Préparation…").setProgress(0,0,true).build();
        boolean paused = s.optBoolean("paused");
        int percent = (int)(100*s.optDouble("progress"));
        return b.setProgress(100, percent, false)
            .setContentText(String.format("%d %% · %.2f Mio/s · ≈ %d s · File %d", percent,
                s.optDouble("speed"), s.optLong("eta"), s.optInt("count")))
            .addAction(0,paused ? "Reprendre" : "Pause",action(paused ? "resume" : "pause",id))
            .addAction(0,"Annuler",action("cancel",id)).build();
    }
    @Override public void onCreate() {
        super.onCreate();
        if (Build.VERSION.SDK_INT >= 26) getSystemService(NotificationManager.class)
            .createNotificationChannel(new NotificationChannel(CHANNEL,"Téléchargements",NotificationManager.IMPORTANCE_LOW));
        wake = getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK,"AnimeSama:episodes");
        wake.setReferenceCounted(false);
    }
    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        latest = startId;
        startForeground(NOTICE,notice(state));
        String request = intent == null ? null : intent.getStringExtra("request");
        io.execute(() -> refresh(request,startId));
        return START_NOT_STICKY;
    }
    private void refresh(String request, int startId) {
        if (next != null) next.cancel(false);
        try {
            if (request != null) Api.request(request);
        } catch (Exception e) {
            main.post(() -> Toast.makeText(this,"Demande refusée",Toast.LENGTH_SHORT).show());
        }
        try {
            JSONObject s = new JSONObject(new String(Api.request(Api.json("transfer","command","","id",0)),StandardCharsets.UTF_8));
            main.post(() -> {
                if (closed || latest != startId) return;
                state = s;
                if (!s.has("id")) {
                    Toast.makeText(this,s.optString("message"),Toast.LENGTH_LONG).show();
                    stopSelfResult(startId);
                    return;
                }
                if (s.optBoolean("paused")) { if (wake.isHeld()) wake.release(); }
                else if (!wake.isHeld()) wake.acquire(30*60*1000L);
                startForeground(NOTICE,notice(s));
                next = io.schedule(() -> refresh(null,startId), 750, TimeUnit.MILLISECONDS);
            });
        } catch (Exception e) {
            main.post(() -> stopSelfResult(startId));
        }
    }
    @Override public void onTimeout(int startId, int type) {
        io.execute(() -> {
            try { Api.request(Api.json("transfer","command","pause","id",state.optLong("id"))); }
            catch (Exception ignored) { }
        });
        stopSelf();
    }
    @Override public void onDestroy() {
        closed = true;
        io.shutdown();
        if (wake.isHeld()) wake.release();
        super.onDestroy();
    }
    @Override public IBinder onBind(Intent intent) { return null; }
}
