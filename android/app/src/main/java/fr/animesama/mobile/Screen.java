package fr.animesama.mobile;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.text.TextUtils;
import android.view.Gravity;
import android.view.View;
import android.widget.*;

import org.json.JSONArray;
import org.json.JSONObject;

abstract class Screen extends Activity {
    static final int MATCH = -1, WRAP = -2;
    static final int ON_HERO = 0xffffffff;
    int BG, INK, MUTED, SURFACE, PANEL, ACCENT, ON_ACCENT, HERO, GLOW;
    int themeMode;
    String profile;
    void enter(View v,int delay) {
        v.animate().cancel();
        v.setAlpha(1f);
        v.setTranslationY(0);
        if (android.provider.Settings.Global.getFloat(getContentResolver(),
                android.provider.Settings.Global.ANIMATOR_DURATION_SCALE,1f)==0) return;
        v.setAlpha(0f);
        v.setTranslationY(dp(12));
        v.animate().alpha(1f).translationY(0f).setStartDelay(delay).setDuration(235)
            .setInterpolator(new android.view.animation.DecelerateInterpolator()).start();
    }
    Palette palette;
    private static Typeface bold, condensed;
    private int generation;
    static final String DEFAULT_SITE = "https://anime-sama.tv/";
    String siteUrl;

    String savedSite() {
        return getSharedPreferences("settings", 0).getString("site", DEFAULT_SITE);
    }

    @Override protected void onCreate(Bundle state) {
        profile=Profiles.current(this);
        siteUrl = Api.setSite(savedSite());
        if (siteUrl == null) siteUrl = Api.setSite(DEFAULT_SITE);
        Palette.load(this);
        themeMode = Palette.preference(this);
        palette = Palette.resolve(themeMode, getResources().getConfiguration());
        if (palette.dark && !(this instanceof PlayerActivity)) setTheme(R.style.AppThemeDark);
        super.onCreate(state);
        BG = palette.background;
        SURFACE = palette.surface;
        PANEL = palette.panel;
        INK = palette.ink;
        MUTED = palette.muted;
        ACCENT = palette.accent;
        ON_ACCENT = palette.dark ? BG : 0xffffffff;
        HERO = palette.hero;
        GLOW = palette.glow;
        if (bold == null) {
            bold = Typeface.createFromAsset(getAssets(), "Lato-Bold.ttf");
            condensed = Typeface.createFromAsset(getAssets(), "bebas/BebasNeue-Regular.ttf");
        }
    }

    void content(View root) {
        root.setBackgroundColor(BG);
        getWindow().setStatusBarColor(BG);
        getWindow().setNavigationBarColor(android.os.Build.VERSION.SDK_INT < 26 ? HERO : BG);
        int systemUi = 0;
        if (!palette.dark) {
            systemUi |= View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            if (android.os.Build.VERSION.SDK_INT >= 26) systemUi |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
        }
        getWindow().getDecorView().setSystemUiVisibility(systemUi);
        // API 35+ lays out even non-fullscreen activities behind system bars.
        if (android.os.Build.VERSION.SDK_INT >= 35) {
            root.setOnApplyWindowInsetsListener((v, insets) -> {
                android.graphics.Insets edges = insets.getInsets(android.view.WindowInsets.Type.systemBars()
                        | android.view.WindowInsets.Type.displayCutout() | android.view.WindowInsets.Type.ime());
                v.setPadding(edges.left, edges.top, edges.right, edges.bottom);
                return insets;
            });
        }
        setContentView(root);
    }

    boolean gone() { return isFinishing() || isDestroyed(); }
    void cancelLoad() { generation++; }
    void load(String input, Api.Result callback) {
        int id = ++generation;
        Api.load(input, (data, error) -> {
            if (!gone() && id == generation) callback.accept(data, error);
        });
    }

    int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }
    int width() { return getResources().getConfiguration().screenWidthDp; }
    LinearLayout.LayoutParams size(int w, int h) {
        return new LinearLayout.LayoutParams(w < 0 ? w : dp(w), h < 0 ? h : dp(h));
    }
    LinearLayout.LayoutParams share(int h) {
        return new LinearLayout.LayoutParams(0, h < 0 ? h : dp(h), 1);
    }
    LinearLayout box(boolean horizontal) {
        LinearLayout l = new LinearLayout(this);
        l.setOrientation(horizontal ? LinearLayout.HORIZONTAL : LinearLayout.VERTICAL);
        if (horizontal) l.setGravity(Gravity.CENTER_VERTICAL);
        return l;
    }
    void space(LinearLayout parent, int n) { parent.addView(new Space(this), size(n, n)); }
    void pad(View v, int x, int y) { v.setPadding(dp(x), dp(y), dp(x), dp(y)); }
    GradientDrawable rounded(int color, int radius) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(radius));
        return bg;
    }
    int withAlpha(int color, int alpha) { return (color & 0x00ffffff) | (alpha << 24); }
    void touch(View v, int color, int radius) {
        v.setBackground(new RippleDrawable(ColorStateList.valueOf(withAlpha(INK, 36)),
                rounded(color, radius), rounded(0xffffffff, radius)));
    }
    TextView text(String value, int sp, int color, boolean strong) {
        TextView v = new TextView(this);
        v.setText(value);
        v.setTextSize(sp);
        v.setTextColor(color);
        if (strong) v.setTypeface(bold);
        v.setIncludeFontPadding(false);
        v.setGravity(Gravity.CENTER_VERTICAL);
        return v;
    }
    TextView display(String value, int sp) {
        TextView v = text(value, sp, ON_HERO, true);
        v.setTypeface(condensed);
        return v;
    }
    void lines(TextView v, int count) {
        v.setMaxLines(count);
        v.setEllipsize(TextUtils.TruncateAt.END);
    }
    Drawable icon(int res, int color, int n) {
        Drawable d = getDrawable(res).mutate();
        d.setTint(color);
        d.setBounds(0, 0, dp(n), dp(n));
        return d;
    }
    TextView button(String title, int bg, int fg, View.OnClickListener click) {
        TextView v = text(title, 15, fg, true);
        v.setGravity(Gravity.CENTER);
        v.setMinHeight(dp(48));
        touch(v, bg, 14);
        pad(v, 12, 8);
        v.setCompoundDrawablePadding(dp(6));
        v.setOnClickListener(click);
        v.setFocusable(true);
        return v;
    }
    ImageView picture(int radius) {
        ImageView v = new ImageView(this);
        v.setScaleType(ImageView.ScaleType.CENTER_CROP);
        v.setBackground(rounded(PANEL, radius));
        v.setClipToOutline(true);
        return v;
    }
    ImageView iconButton(int resource, String label, View.OnClickListener click) {
        ImageView v = new ImageView(this);
        v.setImageDrawable(icon(resource, INK, 24));
        v.setContentDescription(label);
        touch(v, SURFACE, 24);
        pad(v, 12, 12);
        v.setOnClickListener(click);
        v.setFocusable(true);
        return v;
    }
    static String join(JSONArray items, String separator, int limit) {
        StringBuilder answer = new StringBuilder();
        if (items != null) for (int i = 0; i < Math.min(limit, items.length()); i++) {
            if (i > 0) answer.append(separator);
            answer.append(items.optString(i));
        }
        return answer.toString();
    }
    String offlineRoot() {
        return new java.io.File(getFilesDir(), "Downloads").getAbsolutePath();
    }

    void downloadEpisode(String url, String name, Integer index) {
        if (android.os.Build.VERSION.SDK_INT >= 33 &&
                checkSelfPermission("android.permission.POST_NOTIFICATIONS") != android.content.pm.PackageManager.PERMISSION_GRANTED)
            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 601);
        DownloadService.send(this,Api.json("download","root",offlineRoot(),"url",url,"name",name,"index",index));
        Toast.makeText(this,"Ajouté à la file",Toast.LENGTH_SHORT).show();
    }

    void transferPanel(LinearLayout parent) {
        LinearLayout panel = box(false);
        TextView status = text("",14,ACCENT,true);
        ProgressBar meter = new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);
        meter.setMax(10000);
        LinearLayout actions = box(true);
        TextView pause = button("Pause",PANEL,ACCENT,v -> {
            JSONObject s = DownloadService.state;
            DownloadService.send(this,Api.json("transfer","id",s.optLong("id"),"command",
                    s.optBoolean("paused") ? "resume" : "pause"));
        });
        actions.addView(pause, share(48));
        actions.addView(button("Annuler",PANEL,INK,v -> DownloadService.send(this,
                Api.json("transfer","id",DownloadService.state.optLong("id"),"command","cancel"))),share(48));
        panel.addView(status);
        panel.addView(meter,size(MATCH,12));
        panel.addView(actions);
        parent.addView(panel);
        status.setOnClickListener(v -> actions.setVisibility(actions.getVisibility()==View.GONE?View.VISIBLE:View.GONE));
        panel.post(new Runnable() {
            JSONObject last;
            long id;
            @Override public void run() {
                if (!panel.isAttachedToWindow()) return;
                JSONObject s = DownloadService.state;
                if (s != last) {
                    last=s;
                    panel.setVisibility(s.has("id")?View.VISIBLE:View.GONE);
                    if (s.has("id")) {
                        if (id!=s.optLong("id")) meter.setProgress(0);
                        id=s.optLong("id");
                        status.setText(String.format("↓ %s · %.0f %% · %.2f Mio/s · ≈ %d s",
                            s.optString("name"),100*s.optDouble("progress"),s.optDouble("speed"),s.optLong("eta")));
                        pause.setText(s.optBoolean("paused")?"Reprendre":"Pause");
                        android.animation.ObjectAnimator.ofInt(meter,"progress",meter.getProgress(),
                            (int)(10000*s.optDouble("progress"))).setDuration(470).start();
                    }
                }
                panel.postDelayed(this,450);
            }
        });
    }

    void openSite(String url) {
        Uri uri = Uri.parse(url);
        if (!"https".equals(uri.getScheme()) || !Uri.parse(siteUrl).getAuthority().equals(uri.getAuthority())) return;
        try { startActivity(new Intent(Intent.ACTION_VIEW, uri)); }
        catch (ActivityNotFoundException e) {
            Toast.makeText(this, "Aucun navigateur installé.", Toast.LENGTH_SHORT).show();
        }
    }
    void detail(JSONObject title) {
        startActivity(new Intent(this, DetailActivity.class).putExtra("title", title.toString()));
    }
    void message(LinearLayout parent, String error, Runnable retry) {
        parent.removeAllViews();
        TextView label = text(error, 16, MUTED, false);
        label.setGravity(Gravity.CENTER);
        pad(label, 12, 20);
        parent.addView(label, size(MATCH, WRAP));
        if (retry != null)
            parent.addView(button("Réessayer", PANEL, ACCENT, v -> retry.run()), size(MATCH, WRAP));
    }
    void busy(LinearLayout parent) {
        parent.removeAllViews();
        ProgressBar spinner = new ProgressBar(this);
        spinner.setIndeterminateTintList(ColorStateList.valueOf(this instanceof PlayerActivity ? GLOW : ACCENT));
        pad(spinner, 10, 10);
        LinearLayout.LayoutParams lp = size(56, 56);
        lp.gravity = Gravity.CENTER_HORIZONTAL;
        parent.addView(spinner, lp);
    }
    @Override public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level >= TRIM_MEMORY_RUNNING_LOW) Api.clearImages();
    }
}
