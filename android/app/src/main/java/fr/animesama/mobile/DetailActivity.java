package fr.animesama.mobile;

import android.app.AlertDialog;
import android.content.Intent;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.*;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.ArrayList;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public final class DetailActivity extends Screen {
    private JSONObject title, episodes;
    private JSONArray seasons;
    private String slug, url, preferred, host = "";
    private int season, episode, quality;
    private LinearLayout details, controls;
    private TextView save, site;
    private boolean saved;
    private static final String[] QUALITY = {"Éco", "Auto", "HD"};
    private static final String[] CODES = {"eco", "auto", "hd"};

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        try { title = new JSONObject(getIntent().getStringExtra("title")); }
        catch (JSONException e) { finish(); return; }
        slug = title.optString("slug");
        quality = getSharedPreferences("settings", 0).getInt("quality", 0);
        if (state != null) {
            season = state.getInt("season");
            url = state.getString("url");
            preferred = state.getString("preferred");
            host = state.getString("host", "");
        } else {
            Matcher m = Pattern.compile("(?i)[eé]pisodes?\\s+([^\\s]+)").matcher(title.optString("release"));
            if (m.find()) preferred = m.group(1);
            if (title.has("history_label")) preferred = title.optString("history_label");
        }

        LinearLayout root = box(false);
        ScrollView scroll = new ScrollView(this);
        LinearLayout article = box(false);
        scroll.addView(article, MATCH, WRAP);
        root.addView(scroll, size(MATCH, MATCH));
        FrameLayout hero = new FrameLayout(this);
        ImageView art = picture(0);
        hero.addView(art, MATCH, MATCH);
        Api.image(art, title, 1024);
        View shade = new View(this);
        shade.setBackground(new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,
                new int[]{withAlpha(HERO, 22), withAlpha(HERO, 110), HERO}));
        hero.addView(shade, MATCH, MATCH);
        TextView heading = display(title.optString("name"), 36);
        heading.setShadowLayer(dp(4), 0, dp(1), HERO);
        lines(heading, 2);
        pad(heading, 18, 14);
        hero.addView(heading, new FrameLayout.LayoutParams(MATCH, WRAP, Gravity.BOTTOM));
        FrameLayout.LayoutParams back = new FrameLayout.LayoutParams(dp(48), dp(48));
        back.setMargins(dp(14), dp(12), 0, 0);
        hero.addView(iconButton(R.drawable.back, "Retour", v -> finish()), back);
        hero.setBackground(rounded(HERO, 22));
        hero.setClipToOutline(true);
        LinearLayout.LayoutParams banner = size(MATCH, Math.max(194, Math.min(290, width() / 2)));
        banner.setMargins(dp(16), dp(12), dp(16), 0);
        article.addView(hero, banner);
        LinearLayout actions = box(true);
        pad(actions, 16, 12);
        save = button("Ma liste", PANEL, ACCENT, v -> watch(true));
        save.setEnabled(false);
        actions.addView(save, share(WRAP));
        space(actions, 8);
        site = button("Anime-Sama", SURFACE, INK, v -> openSite(url != null ? url :
                siteUrl + "catalogue/" + slug + "/"));
        site.setCompoundDrawables(null, null, icon(R.drawable.link, INK, 17), null);
        actions.addView(site, size(WRAP, WRAP));
        article.addView(actions);
        details = box(false);
        details.setPadding(dp(16), 0, dp(16), dp(24));
        article.addView(details);
        content(root);
        watch(false);
        fetch();
    }

    private void watch(boolean toggle) {
        save.setEnabled(false);
        Library.read(this, toggle ? title : null, !saved, (items, error) -> {
            if (gone()) return;
            if (error != null) {
                Toast.makeText(this, error, Toast.LENGTH_LONG).show();
                save.setText(R.string.retry);
                save.setOnClickListener(v -> watch(false));
            } else {
                saved = false;
                for (int i = 0; i < items.length(); i++)
                    if (slug.equals(items.optJSONObject(i).optString("slug"))) saved = true;
                save.setText(saved ? "Retirer de ma liste" : "+  Ma liste");
                save.setOnClickListener(v -> watch(true));
                if (toggle && saved) {
                    save.setScaleX(.91f);
                    save.setScaleY(.91f);
                    save.animate().scaleX(1f).scaleY(1f).setDuration(320)
                        .setInterpolator(new android.view.animation.OvershootInterpolator(2f)).start();
                }
            }
            save.setEnabled(true);
        });
    }

    private void fetch() {
        busy(details);
        load(Api.json("details", "slug", slug, "release", title.opt("release_url")), (data, error) -> {
            if (error != null) { message(details, error, this::fetch); return; }
            details.removeAllViews();
            seasons = data.optJSONArray("seasons");
            if (seasons.length() > 0) {
                JSONObject initial = data.optJSONObject("initial");
                if (url == null || season >= seasons.length()) {
                    season = initial == null ? 0 : initial.optInt("index");
                    url = initial == null ? seasonUrl() : initial.optString("url");
                }
                controls = box(false);
                controls.setBackground(rounded(SURFACE, 18));
                pad(controls, 12, 12);
                details.addView(controls, size(MATCH, WRAP));
                loadEpisodes();
            } else {
                details.addView(text("Aucune saison vidéo. Ouvre la fiche sur Anime-Sama pour consulter les scans.", 16, MUTED, false));
            }
            space(details, 20);
            String metadata = data.optString("metadata");
            if (!metadata.isEmpty()) details.addView(text(metadata, 14, MUTED, true));
            TextView genres = text(join(data.optJSONArray("genres"), "  ·  ", 8), 14, ACCENT, true);
            details.addView(genres);
            String description = data.optString("synopsis");
            if (!description.isEmpty()) {
                space(details, 18);
                details.addView(text("Synopsis", 21, INK, true));
                space(details, 8);
                TextView synopsis = text(description, 16, INK, false);
                synopsis.setLineSpacing(0, 1.25f);
                details.addView(synopsis);
            }
        });
    }

    private String seasonUrl() { return seasons.optJSONObject(season).optString("url"); }
    private void loadEpisodes() {
        episodes = null;
        controls.removeAllViews();
        LinearLayout row = box(true);
        row.addView(seasonPicker(), share(WRAP));
        controls.addView(row);
        LinearLayout wait = box(false);
        controls.addView(wait);
        busy(wait);
        load(Api.json("episodes", "url", url), (data, error) -> {
            if (error != null) { message(wait, error, this::loadEpisodes); return; }
            episodes = data;
            JSONArray labels = data.optJSONArray("labels");
            int index = title.optInt("history_index", -1);
            episode = url.equals(title.optString("release_url")) && index >= 0 && index < labels.length() ? index : 0;
            for (int i = 0; i < labels.length(); i++)
                if (labels.optString(i).equals(preferred)) { episode = i; break; }
            drawControls();
        });
    }

    private interface Choice { void choose(int index); }

    private View picker(String label, String[] choices, int current, Choice selected) {
        LinearLayout field = box(false);
        touch(field, BG, 12);
        pad(field, 12, 9);
        field.addView(text(label, 12, MUTED, true));
        space(field, 4);
        TextView value = text(choices[current], 16, INK, true);
        lines(value, 1);
        if (choices.length > 1) {
            value.setCompoundDrawables(null, null, icon(R.drawable.down, ACCENT, 18), null);
            field.setOnClickListener(v -> new AlertDialog.Builder(this).setTitle(label)
                    .setSingleChoiceItems(choices, current, (dialog, index) -> {
                        dialog.dismiss();
                        if (current != index) selected.choose(index);
                    }).setNegativeButton("Annuler", null).show());
            field.setFocusable(true);
        }
        field.addView(value, size(MATCH, WRAP));
        return field;
    }

    private View seasonPicker() {
        String[] names = new String[seasons.length()];
        for (int i = 0; i < names.length; i++) names[i] = seasons.optJSONObject(i).optString("label");
        return picker("Saison", names, season, i -> {
            season = i;
            url = seasonUrl();
            preferred = null;
            loadEpisodes();
        });
    }

    private View languagePicker() {
        ArrayList<String> names = new ArrayList<>(), urls = new ArrayList<>();
        names.add(episodes.optString("language"));
        urls.add(url);
        JSONArray languages = episodes.optJSONArray("languages");
        for (int i = 0; i < languages.length(); i++) {
            JSONObject lang = languages.optJSONObject(i);
            if (urls.contains(lang.optString("url"))) continue;
            names.add(lang.optString("label"));
            urls.add(lang.optString("url"));
        }
        return picker("Langue", names.toArray(new String[0]), 0, i -> {
            url = urls.get(i);
            loadEpisodes();
        });
    }

    private String previousTrack;
    private void drawControls() {
        if (!url.equals(previousTrack)) {
            previousTrack=url;
            controls.setTranslationX(dp(20));
            controls.animate().translationX(0).setDuration(230)
                .setInterpolator(new android.view.animation.DecelerateInterpolator()).start();
        }
        controls.removeAllViews();
        LinearLayout first = box(true);
        first.addView(seasonPicker(), share(WRAP));
        space(first, 8);
        first.addView(languagePicker(), share(WRAP));
        controls.addView(first);
        space(controls, 8);
        JSONArray labels = episodes.optJSONArray("labels");
        JSONArray sources = episodes.optJSONArray("hosts").optJSONArray(episode);
        String[] titles = new String[labels.length()];
        for (int i = 0; i < titles.length; i++) titles[i] = "Épisode " + labels.optString(i);
        preferred = labels.optString(episode);
        LinearLayout second = box(true);
        second.addView(picker("Épisode", titles, episode, i -> { episode = i; drawControls(); }), share(WRAP));
        space(second, 8);
        if (sources.length() > 0) {
            String[] mirrors = new String[sources.length() + 1];
            mirrors[0] = "Auto";
            int selected = 0;
            for (int i = 1; i < mirrors.length; i++) {
                mirrors[i] = sources.optString(i - 1);
                if (host.equals(mirrors[i])) selected = i;
            }
            host = mirrors[selected];
            second.addView(picker("Source", mirrors, selected, i -> {
                host = mirrors[i]; drawControls();
            }), share(WRAP));
        }
        controls.addView(second);
        space(controls, 12);
        if (sources.length() == 0) {
            controls.addView(text("Aucune source disponible. Essaie une autre langue ou ouvre Anime-Sama.", 15, MUTED, false));
            return;
        }
        LinearLayout qualities = box(true);
        for (int i = 0; i < QUALITY.length; i++) {
            final int q = i;
            TextView value = button(QUALITY[i], q == quality ? PANEL : SURFACE, q == quality ? ACCENT : MUTED, v -> {
                quality = q;
                getSharedPreferences("settings", 0).edit().putInt("quality", q).apply();
                drawControls();
            });
            value.setSelected(q == quality);
            qualities.addView(value, share(WRAP));
        }
        controls.addView(qualities);
        space(controls, 10);
        TextView play = button("Lecture  ·  " + titles[episode], ACCENT, ON_ACCENT, v -> {
            ArrayList<String> attempts = new ArrayList<>();
            for (int i = 0; i < sources.length(); i++) {
                String mirror = sources.optString(i);
                if (!host.equals("Auto") && !host.equals(mirror)) continue;
                // Same priority as the desktop player. Uqload often has a lighter rendition.
                int priority = mirror.equals("Uqload") ? 0 : attempts.size();
                attempts.add(priority, Api.json("stream", "url", url, "episode", episode,
                        "host", mirror, "quality", CODES[quality]));
            }
            Intent intent = new Intent(this, PlayerActivity.class)
                    .putStringArrayListExtra("attempts", attempts)
                    .putExtra("label", title.optString("name") + "  ·  " + titles[episode])
                    .putExtra("history", Api.json("played", "name", title.optString("name"),
                            "image", title.opt("image"), "url", url, "index", episode,
                            "episode", labels.optString(episode), "kind", seasons.optJSONObject(season).optString("label")))
                    .putExtra("site", url);
            startActivity(intent);
        });
        play.setCompoundDrawables(icon(R.drawable.play, ON_ACCENT, 22), null, null, null);
        controls.addView(play, size(MATCH, WRAP));
        space(controls, 10);
        LinearLayout downloads = box(true);
        TextView download=button("↓ Épisode", PANEL, ACCENT,
                v -> downloadEpisode(url, title.optString("name"), episode));
        downloads.addView(download, share(48));
        final int index=episode;
        final String track=url;
        final String path=android.net.Uri.parse(track).getEncodedPath();
        download.post(new Runnable() {
            long last=-1;
            @Override public void run() {
                if (!download.isAttachedToWindow() || !track.equals(url) || index!=episode) return;
                JSONObject job=DownloadService.state;
                if (job.has("id") && job.optInt("index",-1)==index && job.optString("path").equals(path)) {
                    download.setText(String.format("↓ %.0f %%",100*job.optDouble("part")));
                    download.setEnabled(false);
                    last=job.optLong("id");
                } else if (last!=0) {
                    last=0;
                    download.setText("↓ Épisode");
                    download.setEnabled(true);
                    Api.load(Api.json("offline","root",offlineRoot()),(data,error)->{
                        if (gone() || !download.isAttachedToWindow() || error!=null) return;
                        JSONArray items=data.optJSONArray("items");
                        for (int i=0;items!=null && i<items.length();i++) {
                            JSONObject item=items.optJSONObject(i);
                            if (track.equals(item.optString("url")) && item.optInt("index")==index) {
                                download.setText("✓ Hors ligne");
                                download.setTextColor(0xff29bd7a);
                                download.setEnabled(false);
                                download.setScaleX(.87f);
                                download.setScaleY(.87f);
                                download.animate().scaleX(1f).scaleY(1f).setDuration(320)
                                    .setInterpolator(new android.view.animation.OvershootInterpolator()).start();
                                download.removeCallbacks(this);
                                return;
                            }
                        }
                    });
                }
                download.postDelayed(this,550);
            }
        });
        space(downloads, 8);
        downloads.addView(button("↓ Saison", PANEL, ACCENT,
                v -> downloadEpisode(url, title.optString("name"), null)), share(48));
        controls.addView(downloads);
        transferPanel(controls);
    }

    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putInt("season", season);
        state.putString("url", url);
        state.putString("preferred", preferred);
        state.putString("host", host);
    }
}
