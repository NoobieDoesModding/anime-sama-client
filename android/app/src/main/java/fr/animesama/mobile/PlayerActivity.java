package fr.animesama.mobile;

import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TextView;

import androidx.media3.common.AudioAttributes;
import androidx.media3.common.C;
import androidx.media3.common.MediaItem;
import androidx.media3.common.MimeTypes;
import androidx.media3.common.PlaybackException;
import androidx.media3.common.Player;
import androidx.media3.common.VideoSize;
import androidx.media3.exoplayer.DefaultLoadControl;
import androidx.media3.exoplayer.ExoPlayer;
import androidx.media3.exoplayer.hls.HlsMediaSource;
import androidx.media3.ui.PlayerView;

@androidx.annotation.OptIn(markerClass = androidx.media3.common.util.UnstableApi.class)
public final class PlayerActivity extends Screen {
    private ExoPlayer player;
    private PlayerView video;
    private LinearLayout status, toolbar;
    private TextView resolution;
    private long position;
    private long skipSession;
    private boolean skipFinished, recorded;
    private final Runnable checkCredits = new Runnable() {
        @Override public void run() {
            if (player == null || !player.isPlaying() || skipSession == 0 || skipFinished) return;
            long target = Api.skipTarget(skipSession, player.getCurrentPosition(), player.getDuration());
            if (target < 0) {
                skipFinished = true;
                return;
            }
            if (target > 0) player.seekTo(target);
            video.removeCallbacks(this);
            if (player != null && player.isPlaying()) video.postDelayed(this, 350);
        }
    };
    private boolean play = true;
    private int attempt;
    private java.util.ArrayList<String> attempts;
    private final Runnable stalled = () -> failure("Le chargement prend trop de temps.");

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        attempts = getIntent().getStringArrayListExtra("attempts");
        if (state != null) {
            position = state.getLong("position");
            play = state.getBoolean("play", true);
        }
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        FrameLayout root = new FrameLayout(this);
        video = new PlayerView(this);
        video.setShowBuffering(PlayerView.SHOW_BUFFERING_ALWAYS);
        video.setShowNextButton(false);
        video.setShowPreviousButton(false);
        root.addView(video, MATCH, MATCH);
        toolbar = box(true);
        toolbar.setBackgroundColor(withAlpha(HERO, 210));
        pad(toolbar, 12, 6);
        toolbar.addView(iconButton(R.drawable.back, "Retour à la fiche", v -> finish()), size(48, 48));
        space(toolbar, 12);
        TextView label = text(getIntent().getStringExtra("label"), 16, ON_HERO, true);
        lines(label, 1);
        toolbar.addView(label, share(WRAP));
        resolution = text("", 14, GLOW, true);
        toolbar.addView(resolution);
        root.addView(toolbar, new FrameLayout.LayoutParams(MATCH, WRAP, Gravity.TOP));
        status = box(false);
        status.setGravity(Gravity.CENTER);
        status.setBackground(rounded(withAlpha(HERO, 248), 18));
        pad(status, 18, 12);
        root.addView(status, new FrameLayout.LayoutParams(
                dp(Math.min(380, width() - 24)), WRAP, Gravity.CENTER));
        video.setControllerVisibilityListener((PlayerView.ControllerVisibilityListener) visibility ->
                toolbar.setVisibility(status.getVisibility() == View.VISIBLE ? View.VISIBLE : visibility));
        setContentView(root);
    }

    @Override public void onWindowFocusChanged(boolean focus) {
        super.onWindowFocusChanged(focus);
        if (focus) getWindow().getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
    }

    @Override protected void onStart() {
        super.onStart();
        resolve();
    }

    private void resolve() {
        release();
        status.setVisibility(View.VISIBLE);
        toolbar.setVisibility(View.VISIBLE);
        busy(status);
        resolution.setText("");
        status.addView(text("Préparation de la vidéo…", 15, ON_HERO, true), size(WRAP, WRAP));
        video.setUseController(false);
        load(attempts.get(attempt), (data, error) -> {
            if (error != null) { failure(error); return; }
            org.json.JSONObject episode = data.optJSONObject("skip");
            if (episode != null && skipSession == 0) {
                android.content.SharedPreferences prefs = getSharedPreferences("settings", 0);
                skipSession = Api.beginSkip(episode.optInt("mal"), episode.optInt("number"),
                        prefs.getBoolean("skip_intro", true), prefs.getBoolean("skip_outro", true));
            }
            startVideo(data.optString("url"));
        });
    }

    private void startVideo(String url) {
        status.setVisibility(View.GONE);
        video.setUseController(true);
        DefaultLoadControl buffers = new DefaultLoadControl.Builder()
                .setBufferDurationsMs(6000, 20000, 1200, 2400)
                .setTargetBufferBytes(24 * 1024 * 1024).build();
        ExoPlayer engine = new ExoPlayer.Builder(this)
                .setLoadControl(buffers)
                .setSeekBackIncrementMs(10000).setSeekForwardIncrementMs(10000)
                .setAudioAttributes(new AudioAttributes.Builder().setUsage(C.USAGE_MEDIA)
                        .setContentType(C.AUDIO_CONTENT_TYPE_MOVIE).build(), true)
                .setHandleAudioBecomingNoisy(true).build();
        player = engine;
        video.setPlayer(engine);
        engine.addListener(new Player.Listener() {
            @Override public void onIsPlayingChanged(boolean playing) {
                if (player != engine) return;
                video.removeCallbacks(checkCredits);
                if (playing && !recorded) {
                    recorded = true;
                    History.update(PlayerActivity.this, getIntent().getStringExtra("history"), null, null, null);
                }
                if (playing && skipSession != 0 && !skipFinished) video.post(checkCredits);
            }
            @Override public void onVideoSizeChanged(VideoSize size) {
                if (size.height > 0) resolution.setText(getString(R.string.resolution, size.width, size.height));
            }
            @Override public void onPlaybackStateChanged(int state) {
                if (player != engine) return;
                video.removeCallbacks(stalled);
                if (state == Player.STATE_BUFFERING) video.postDelayed(stalled, 25000);
            }
            @Override public void onPlayerError(PlaybackException error) {
                if (player == engine) failure("Lecture impossible (" + error.getErrorCodeName() + ").");
            }
        });
        MediaItem item = new MediaItem.Builder().setUri(url).setMimeType(MimeTypes.APPLICATION_M3U8).build();
        engine.setMediaSource(new HlsMediaSource.Factory(VideoNetwork.factory(this)).createMediaSource(item), position);
        engine.setPlayWhenReady(play);
        engine.prepare();
    }

    private void failure(String message) {
        release();
        if (attempt + 1 < attempts.size()) {
            attempt++;
            resolve();
            return;
        }
        video.setUseController(false);
        status.setVisibility(View.VISIBLE);
        toolbar.setVisibility(View.VISIBLE);
        status.removeAllViews();
        TextView reason = text(message, 15, ON_HERO, true);
        reason.setGravity(Gravity.CENTER);
        status.addView(reason, size(MATCH, WRAP));
        space(status, 12);
        LinearLayout row = box(true);
        row.addView(button("Relancer", GLOW, HERO, v -> { attempt = 0; play = true; resolve(); }));
        space(row, 10);
        row.addView(button("Anime-Sama", SURFACE, INK, v -> openSite(getIntent().getStringExtra("site"))));
        status.addView(row, size(WRAP, WRAP));
    }

    private void release() {
        cancelLoad();
        video.removeCallbacks(checkCredits);
        video.removeCallbacks(stalled);
        if (player == null) return;
        position = Math.max(0, player.getCurrentPosition());
        play = player.getPlayWhenReady();
        ExoPlayer previous = player;
        player = null;
        video.setPlayer(null);
        previous.release();
    }

    @Override protected void onPause() {
        if (player != null) {
            play = player.getPlayWhenReady();
            player.pause();
        }
        super.onPause();
    }
    @Override protected void onResume() {
        super.onResume();
        if (player != null) player.setPlayWhenReady(play);
    }
    @Override protected void onStop() {
        boolean resume = play;
        release();
        play = resume;
        super.onStop();
    }
    @Override protected void onDestroy() {
        if (skipSession != 0) Api.endSkip(skipSession);
        super.onDestroy();
    }
    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putLong("position", player == null ? position : player.getCurrentPosition());
        state.putBoolean("play", play);
    }
}
