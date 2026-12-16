package fr.animesama.mobile;

import android.content.Intent;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.*;

import androidx.recyclerview.widget.GridLayoutManager;
import androidx.recyclerview.widget.LinearLayoutManager;
import androidx.recyclerview.widget.RecyclerView;

import org.json.JSONArray;
import org.json.JSONObject;

public final class MainActivity extends Screen {
    private static final int HOME = 0, CATALOGUE = 1, LATEST = 2, SAVED = 3;
    private static final String[] TABS = {"Découvrir", "Catalogue", "Épisodes", "Ma liste"};
    private static final int[] ICONS = {R.drawable.discover, R.drawable.grid, R.drawable.bolt, R.drawable.bookmark};
    private final TextView[] tabs = new TextView[4];
    private LinearLayout top, body;
    private EditText search;
    private int tab, page = 1, feature;
    private String query = "";
    private JSONObject home;
    private boolean started, history;
    private static final int IMPORT = 61, EXPORT = 62;
    private android.window.OnBackInvokedCallback homeCallback;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (state != null) {
            tab = state.getInt("tab");
            history = state.getBoolean("history");
            query = state.getString("query", "");
            page = state.getInt("page", 1);
            feature = state.getInt("feature");
        }
        LinearLayout root = box(false);
        top = box(false);
        root.addView(top, size(MATCH, WRAP));
        body = box(false);
        body.setGravity(Gravity.CENTER);
        root.addView(body, new LinearLayout.LayoutParams(MATCH, 0, 1));
        LinearLayout bar = box(true);
        bar.setBackground(rounded(SURFACE, 34));
        bar.setElevation(dp(6));
        pad(bar, 5, 5);
        for (int i = 0; i < tabs.length; i++) {
            final int index = i;
            TextView item = button(TABS[i], SURFACE, MUTED, v -> {
                if (index == CATALOGUE && tab == CATALOGUE) focusSearch();
                else navigate(index);
            });
            item.setTextSize(width() < 350 ? 11 : 12);
            item.setMinHeight(dp(56));
            pad(item, 1, 5);
            item.setCompoundDrawablePadding(dp(4));
            bar.addView(item, share(WRAP));
            tabs[i] = item;
        }
        LinearLayout.LayoutParams dock = size(Math.min(420, width() - 24), WRAP);
        dock.gravity = Gravity.CENTER_HORIZONTAL;
        dock.setMargins(0, dp(4), 0, dp(10));
        root.addView(bar, dock);
        content(root);
        navigate(tab);
        checkForUpdatesIfDue();
    }

    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putInt("tab", tab);
        state.putBoolean("history", history);
        state.putInt("page", page);
        state.putString("query", query);
        state.putInt("feature", feature);
    }

    @Override protected void onResume() {
        super.onResume();
        if (started && themeMode != Palette.preference(this)) {
            recreate();
            return;
        }
        if (started && tab == SAVED) saved();
        started = true;
    }

    private void checkForUpdatesIfDue() {
        android.content.SharedPreferences prefs = getSharedPreferences("settings", 0);
        if (!prefs.getBoolean("auto_updates", true)) return;
        long now = System.currentTimeMillis();
        long previous = prefs.getLong("last_update_check", 0);
        if (now - previous < 24L * 60 * 60 * 1000) return;
        prefs.edit().putLong("last_update_check", now).apply();
        UpdateManager.check((release, error) -> {
            if (gone()) return;
            if (error == null && release != null) {
                UpdateFlow.offer(this, release);
            }
        });
    }

    // API 23–32 need this callback. navigate() registers the gesture callback on 33+.
    @android.annotation.SuppressLint("GestureBackNavigation")
    @Override public void onBackPressed() {
        if (tab == HOME) super.onBackPressed();
        else navigate(HOME);
    }

    private void navigate(int next) {
        cancelLoad();
        if (search != null) closeKeyboard();
        tab = next;
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            if (homeCallback != null) getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(homeCallback);
            homeCallback = null;
            if (tab != HOME) {
                homeCallback = () -> navigate(HOME);
                getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                        android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, homeCallback);
            }
        }
        for (int i = 0; i < tabs.length; i++) {
            int color = i == tab ? ON_ACCENT : MUTED;
            touch(tabs[i], i == tab ? ACCENT : SURFACE, 26);
            tabs[i].setTextColor(color);
            tabs[i].setSelected(i == tab);
            tabs[i].setCompoundDrawables(null, icon(ICONS[i], color, 22), null, null);
        }
        top.removeAllViews();
        LinearLayout head = box(true);
        pad(head, 16, 6);
        ImageView logo = new ImageView(this);
        logo.setImageResource(R.drawable.logo);
        logo.setColorFilter(ACCENT);
        head.addView(logo, size(35, 35));
        space(head, 9);
        TextView heading = text(tab == HOME ? "Anime-Sama" : TABS[tab], width() < 350 ? 20 : 23, INK, true);
        lines(heading, 1);
        head.addView(heading, share(48));
        head.addView(iconButton(R.drawable.settings, "Réglages",
                v -> startActivity(new android.content.Intent(this, SettingsActivity.class))), size(48, 48));
        if (tab != CATALOGUE) {
            space(head, 6);
            head.addView(iconButton(R.drawable.search, "Rechercher", v -> {
                navigate(CATALOGUE);
                focusSearch();
            }), size(48, 48));
        }
        top.addView(head, size(MATCH, WRAP));
        if (tab == SAVED) {
            LinearLayout choices = box(true);
            pad(choices, 16, 4);
            choices.addView(button("Sélection", history ? PANEL : ACCENT, history ? ACCENT : ON_ACCENT,
                    v -> { history = false; navigate(SAVED); }), share(WRAP));
            space(choices, 8);
            choices.addView(button("Historique", history ? ACCENT : PANEL, history ? ON_ACCENT : ACCENT,
                    v -> { history = true; navigate(SAVED); }), share(WRAP));
            top.addView(choices);
            if (history) {
                LinearLayout transfer = box(true);
                pad(transfer, 16, 2);
                transfer.addView(button("Importer JSON", BG, ACCENT, v -> document(IMPORT)), share(WRAP));
                transfer.addView(button("Exporter JSON", BG, ACCENT, v -> document(EXPORT)), share(WRAP));
                top.addView(transfer);
            }
            saved();
        }
        else if (tab == CATALOGUE) {
            searchBox();
            catalogue(page);
        } else if (home == null || next == LATEST) {
            busy(body);
            load(Api.json("home"), (data, error) -> {
                if (error != null) message(body, error, () -> navigate(tab));
                else {
                    home = data;
                    showHome();
                }
            });
        } else showHome();
    }

    private void document(int action) {
        Intent intent = new Intent(action == IMPORT ? Intent.ACTION_OPEN_DOCUMENT : Intent.ACTION_CREATE_DOCUMENT)
                .addCategory(Intent.CATEGORY_OPENABLE).setType(action == IMPORT ? "*/*" : "application/json");
        if (action == EXPORT) intent.putExtra(Intent.EXTRA_TITLE, "anime-sama-historique.json");
        try { startActivityForResult(intent, action); }
        catch (android.content.ActivityNotFoundException e) {
            Toast.makeText(this, "Aucun gestionnaire de fichiers installé.", Toast.LENGTH_SHORT).show();
        }
    }

    @Override protected void onActivityResult(int request, int code, Intent data) {
        super.onActivityResult(request, code, data);
        if ((request == IMPORT || request == EXPORT) && code == RESULT_OK && data != null && data.getData() != null)
            History.update(this, null, request == IMPORT ? data.getData() : null,
                    request == EXPORT ? data.getData() : null, null);
    }

    private void saved() {
        busy(body);
        if (history) {
            History.update(this, null, null, null, (titles, error) -> {
                if (gone() || tab != SAVED || !history) return;
                if (error != null) message(body, error, this::saved);
                else if (titles.length() == 0) message(body, "Aucun épisode visionné.", null);
                else grid(titles);
            });
            return;
        }
        Library.read(this, null, false, (titles, error) -> {
            if (gone() || tab != SAVED || history) return;
            if (error != null) message(body, error, this::saved);
            else if (titles.length() == 0) message(body, "Ta liste est vide.\nAjoute un titre depuis sa fiche.", null);
            else grid(titles);
        });
    }

    private void focusSearch() {
        search.requestFocus();
        search.selectAll();
        search.post(() -> getSystemService(InputMethodManager.class).showSoftInput(search, 0));
    }
    private void closeKeyboard() {
        getSystemService(InputMethodManager.class).hideSoftInputFromWindow(top.getWindowToken(), 0);
        search.clearFocus();
    }
    private void searchBox() {
        LinearLayout row = box(true);
        row.setBackground(rounded(SURFACE, 16));
        row.setFocusableInTouchMode(true);
        search = new EditText(this);
        search.setText(query);
        search.setHint("Rechercher un anime");
        search.setTextSize(16);
        search.setTextColor(INK);
        search.setHintTextColor(MUTED);
        search.setBackground(null);
        search.setSingleLine();
        search.setInputType(InputType.TYPE_CLASS_TEXT);
        search.setImeOptions(EditorInfo.IME_ACTION_SEARCH);
        pad(search, 14, 8);
        search.setOnEditorActionListener((v, action, event) -> {
            if (action == EditorInfo.IME_ACTION_SEARCH || (event != null &&
                    event.getKeyCode() == KeyEvent.KEYCODE_ENTER && event.getAction() == KeyEvent.ACTION_DOWN)) {
                submit();
                return true;
            }
            return false;
        });
        row.addView(search, share(50));
        row.addView(iconButton(R.drawable.search, "Lancer la recherche", v -> submit()), size(48, 48));
        LinearLayout.LayoutParams lp = size(MATCH, WRAP);
        lp.setMargins(dp(16), 0, dp(16), dp(12));
        top.addView(row, lp);
    }
    private void submit() {
        closeKeyboard();
        query = search.getText().toString().trim();
        catalogue(1);
    }
    private void catalogue(int number) {
        page = number;
        busy(body);
        load(Api.json("search", "query", query, "page", page), (data, error) -> {
            if (error != null) { message(body, error, () -> catalogue(page)); return; }
            JSONArray items = data.optJSONArray("titles");
            if (items.length() == 0 && page == 1) {
                message(body, "Aucun résultat pour « " + query + " ».", null);
                return;
            }
            grid(items);
            if (page == 1 && !data.optBoolean("has_next")) return;
            LinearLayout paging = box(true);
            pad(paging, 16, 4);
            TextView prev = button("Précédent", PANEL, ACCENT, v -> catalogue(page - 1));
            TextView next = button("Suivant", PANEL, ACCENT, v -> catalogue(page + 1));
            prev.setVisibility(page > 1 ? View.VISIBLE : View.INVISIBLE);
            next.setVisibility(data.optBoolean("has_next") ? View.VISIBLE : View.INVISIBLE);
            paging.addView(prev, share(WRAP));
            TextView indicator = text("Page " + page, 14, MUTED, true);
            pad(indicator, 12, 0);
            paging.addView(indicator);
            paging.addView(next, share(WRAP));
            body.addView(paging, size(MATCH, WRAP));
        });
    }

    private void grid(JSONArray titles) {
        body.removeAllViews();
        RecyclerView grid = new RecyclerView(this);
        grid.setLayoutManager(new GridLayoutManager(this, Math.max(2, width() / 170)));
        grid.setAdapter(new Cards(titles, false, false));
        pad(grid, 10, 4);
        grid.setClipToPadding(false);
        body.addView(grid, new LinearLayout.LayoutParams(MATCH, 0, 1));
    }

    private void showHome() {
        if (tab == LATEST) {
            grid(home.optJSONArray("episodes"));
            return;
        }
        body.removeAllViews();
        ScrollView scroll = new ScrollView(this);
        scroll.setVerticalScrollBarEnabled(false);
        LinearLayout feed = box(false);
        scroll.addView(feed, MATCH, WRAP);
        body.addView(scroll, size(MATCH, MATCH));
        JSONArray features = home.optJSONArray("featured");
        if (features.length() > 0) {
            FrameLayout hero = new FrameLayout(this);
            hero.setBackground(rounded(HERO, 22));
            hero.setClipToOutline(true);
            int minHeight = Math.round(220 * Math.max(1f, getResources().getConfiguration().fontScale));
            LinearLayout.LayoutParams lp = size(MATCH, Math.max(minHeight, Math.min(310, width() * 3 / 5)));
            lp.setMargins(dp(16), dp(4), dp(16), 0);
            feed.addView(hero, lp);
            feature(hero, features);
        }
        rail(feed, "Derniers épisodes", "episodes");
        rail(feed, "Pépites à voir", "gems");
        rail(feed, "Classiques", "classics");
        rail(feed, "Nouveautés", "new_titles");
        rail(feed, "Derniers scans", "scans");
        space(feed, 20);
    }

    private void feature(FrameLayout hero, JSONArray items) {
        if (hero.getChildAt(0) instanceof ImageView) Api.cancelImage((ImageView) hero.getChildAt(0));
        hero.removeAllViews();
        feature = feature % items.length();
        JSONObject item = items.optJSONObject(feature);
        ImageView backdrop = picture(0);
        hero.addView(backdrop, MATCH, MATCH);
        Api.image(backdrop, item, 1024);
        View shade = new View(this);
        shade.setBackground(new GradientDrawable(GradientDrawable.Orientation.LEFT_RIGHT,
                new int[]{HERO, withAlpha(HERO, 235), withAlpha(HERO, 190), withAlpha(HERO, 15)}));
        hero.addView(shade, MATCH, MATCH);
        LinearLayout caption = box(false);
        caption.setGravity(Gravity.CENTER_VERTICAL);
        pad(caption, 18, 12);
        String counter = items.length() > 1 ? "   " + (feature + 1) + " / " + items.length() : "";
        TextView featured = text("À L’AFFICHE" + counter, 12, GLOW, true);
        featured.setLetterSpacing(0.12f);
        caption.addView(featured);
        space(caption, 8);
        TextView name = display(item.optString("name"), width() < 360 ? 29 : 35);
        name.setShadowLayer(dp(4), 0, dp(1), HERO);
        lines(name, 2);
        caption.addView(name);
        TextView genres = text(join(item.optJSONArray("genres"), "  /  ", 3), 13, ON_HERO, true);
        genres.setShadowLayer(dp(3), 0, dp(1), HERO);
        lines(genres, 1);
        if (genres.length() > 0) caption.addView(genres);
        space(caption, 12);
        TextView cta = button("Voir la fiche", GLOW, HERO, v -> detail(item));
        cta.setCompoundDrawables(null, null, icon(R.drawable.next, HERO, 17), null);
        caption.addView(cta, size(WRAP, WRAP));
        hero.addView(caption, new FrameLayout.LayoutParams(dp(Math.min(390, width() - 98)), MATCH));
        hero.setOnClickListener(v -> detail(item));
        if (items.length() > 1) {
            ImageView next = iconButton(R.drawable.next, "Sélection suivante", v -> {
                feature++;
                feature(hero, items);
            });
            FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(dp(48), dp(48), Gravity.BOTTOM | Gravity.END);
            lp.setMargins(0, 0, dp(12), dp(14));
            next.setImageDrawable(icon(R.drawable.next, HERO, 24));
            touch(next, GLOW, 24);
            hero.addView(next, lp);
        }
    }

    private void rail(LinearLayout feed, String label, String key) {
        JSONArray items = home.optJSONArray(key);
        if (items.length() == 0) return;
        LinearLayout title = box(true);
        title.setPadding(dp(16), dp(14), dp(16), 0);
        title.addView(text(label, 21, INK, true), share(42));
        if (key.equals("episodes"))
            title.addView(button("Tout voir", BG, ACCENT, v -> navigate(LATEST)), size(WRAP, WRAP));
        feed.addView(title);
        RecyclerView row = new RecyclerView(this);
        row.setLayoutManager(new LinearLayoutManager(this, RecyclerView.HORIZONTAL, false));
        row.setAdapter(new Cards(items, true, key.equals("scans")));
        row.setNestedScrollingEnabled(false);
        row.setClipToPadding(false);
        pad(row, 10, 0);
        feed.addView(row, size(MATCH, WRAP));
    }

    private final class Card extends RecyclerView.ViewHolder {
        final ImageView art;
        final TextView name, small;
        Card(LinearLayout layout, boolean rail) {
            super(layout);
            int cardWidth = rail ? Math.min(224, width() / 2 + 5) : width() / Math.max(2, width() / 170) - 10;
            layout.setLayoutParams(new RecyclerView.LayoutParams(rail ? dp(cardWidth) : MATCH, WRAP));
            touch(layout, BG, 15);
            pad(layout, 6, 6);
            art = picture(14);
            layout.addView(art, size(MATCH, (cardWidth - 12) * 9 / 16));
            space(layout, 7);
            name = text("", 15, INK, true);
            lines(name, rail ? 1 : 2);
            layout.addView(name, size(MATCH, WRAP));
            space(layout, 3);
            small = text("", 13, ACCENT, true);
            lines(small, 1);
            layout.addView(small, size(MATCH, WRAP));
        }
    }
    private final class Cards extends RecyclerView.Adapter<Card> {
        final JSONArray titles;
        final boolean rail, scans;
        Cards(JSONArray titles, boolean rail, boolean scans) {
            this.titles = titles; this.rail = rail; this.scans = scans;
        }
        @Override public void onViewRecycled(Card card) {
            Api.cancelImage(card.art);
            card.art.setImageDrawable(null);
        }
        @Override public int getItemCount() { return titles.length(); }
        @Override public Card onCreateViewHolder(ViewGroup parent, int type) { return new Card(box(false), rail); }
        @Override public void onBindViewHolder(Card card, int index) {
            JSONObject t = titles.optJSONObject(index);
            card.name.setText(t.optString("name"));
            String subtitle = t.isNull("release") ? join(t.optJSONArray("languages"), " / ", 3) : t.optString("release");
            if (subtitle.isEmpty()) subtitle = join(t.optJSONArray("formats"), " · ", 3);
            card.small.setText(subtitle);
            Api.image(card.art, t, 480);
            card.itemView.setOnClickListener(v -> {
                if ((scans || t.optBoolean("chapter")) && !t.isNull("release_url")) openSite(t.optString("release_url"));
                else detail(t);
            });
        }
    }
}
