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
    private static final int HOME = 0, CATALOGUE = 1, OFFLINE = 2, SAVED = 3, MANGA = 4;
    private static final String[] TABS = {"Découvrir", "Catalogue", "Hors ligne", "Ma liste", "Mangas"};
    private static final int[] ICONS = {R.drawable.discover, R.drawable.grid, R.drawable.down, R.drawable.bookmark, R.drawable.bookmark};
    private final TextView[] tabs = new TextView[5];
    private LinearLayout top, body;
    private EditText search;
    private int tab, page = 1, feature;
    private String mangaQuery="";
    private boolean choosing;
    void selectedProfile(){
        if(!choosing)return;
        choosing=false;
        navigate(tab);
        checkForUpdatesIfDue();
    }
    void switchProfile(){
        cancelLoad();
        choosing=false;
        tab=HOME;
        history=false;
        query="";
        page=1;
        feature=0;
        recreate();
    }
    void refreshAvatar(){
        if(!choosing) navigate(tab);
    }
    private String query = "";
    private JSONObject home;
    private boolean started, history;
    private static final int IMPORT = 61, EXPORT = 62;
    private android.window.OnBackInvokedCallback homeCallback;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        if (state != null) {
            mangaQuery=state.getString("mangaQuery","");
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
        enter(bar,60);
        choosing=true;
        if(state==null || state.getBoolean("choosing")) Profiles.show(this,true);
        else selectedProfile();
    }

    @Override protected void onSaveInstanceState(Bundle state) {
        super.onSaveInstanceState(state);
        state.putBoolean("choosing",choosing);
        state.putString("mangaQuery",mangaQuery);
        state.putInt("tab", tab);
        state.putBoolean("history", history);
        state.putInt("page", page);
        state.putString("query", query);
        state.putInt("feature", feature);
    }

    @Override protected void onResume() {
        super.onResume();
        if (started && (themeMode != Palette.preference(this) || !siteUrl.equals(savedSite()))) {
            recreate();
            return;
        }
        if (started && !choosing && tab == SAVED) saved();
        if (started && !choosing && tab == MANGA) refreshReading();
        if (started && tab == OFFLINE) offline();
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
        enter(body,0);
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
        head.addView(Profiles.switcher(this),size(40,40));
        space(head,6);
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
        } else if (tab == MANGA) {
            searchBox();
            reading=box(false);
            top.addView(reading);
            refreshReading();
            mangaSearch(mangaQuery);
        } else if (tab == OFFLINE) {
            offline();
        } else if (home == null) {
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

    private void offline() {
        busy(body);
        load(Api.json("offline", "root", offlineRoot()), (data, error) -> {
            if (error != null) { message(body, error, this::offline); return; }
            JSONArray items = data.optJSONArray("items");
            body.removeAllViews();
            ScrollView scroll = new ScrollView(this);
            LinearLayout list = box(false);
            pad(list, 16, 8);
            transferPanel(list);
            list.addView(button("Actualiser", PANEL, ACCENT, v -> offline()), size(MATCH, 48));
            if (items == null || items.length() == 0) {
                list.addView(text(data.optString("message", "Télécharge un épisode depuis sa fiche."), 16, INK, false));
            }
            for (int i = 0; items != null && i < items.length(); i++) {
                JSONObject item = items.optJSONObject(i);
                String label = item.optString("name") + " · " + item.optString("kind")
                        + " · Ép. " + item.optString("episode");
                space(list, 8);
                list.addView(button(label, SURFACE, INK, v -> startActivity(
                        new Intent(this, PlayerActivity.class).putExtra("local", item.optString("file"))
                            .putExtra("history", item.toString()).putExtra("label", label)
                            .putExtra("site", item.optString("url")))), size(MATCH, WRAP));
            }
            scroll.addView(list);
            body.addView(scroll, MATCH, MATCH);
        });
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
        search.setText(tab==MANGA?mangaQuery:query);
        search.setHint(tab==MANGA?"Rechercher un manga":"Rechercher un anime");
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
        if(tab==MANGA){
            mangaQuery=search.getText().toString().trim();
            mangaSearch(mangaQuery);
            return;
        }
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

    private LinearLayout reading;
    private void refreshReading(){
        if(reading==null)return;
        reading.removeAllViews();
        JSONArray items=MangaReaderActivity.recent(this);
        if(items.length()==0)return;
        HorizontalScrollView strip=new HorizontalScrollView(this);
        LinearLayout row=box(true);
        pad(row,12,4);
        for(int i=0;i<items.length();i++){
            JSONObject entry=items.optJSONObject(i);
            String label=entry.optString("title")+" · p. "+(entry.optInt("page")+1);
            TextView resume=button("Reprendre  ·  "+label,PANEL,ACCENT,v->startActivity(
                new Intent(this,MangaReaderActivity.class).putExtra("chapter",entry.optString("chapter"))
                    .putExtra("title",entry.optString("title"))));
            lines(resume,2);
            row.addView(resume,size(260,WRAP));
            space(row,8);
        }
        strip.addView(row);
        reading.addView(strip);
    }
    private void showFeed(LinearLayout feed){
        ScrollView scroll=new ScrollView(this);
        scroll.addView(feed);
        body.addView(scroll,MATCH,MATCH);
        enter(scroll,0);
    }
    private void mangaSearch(String query) {
        busy(body);
        load(Api.json("manga_search", "query", query, "page", 1), (data, error) -> {
            if (error != null) { message(body, error, () -> mangaSearch(query)); return; }
            body.removeAllViews();
            if (tab != MANGA) return;
            JSONArray titles = data.optJSONArray("titles");
            LinearLayout feed = box(false);
            pad(feed, 16, 8);
            feed.addView(text(query.isEmpty() ? "Mangas populaires" : "Résultats MangaDex",
                    21, INK, true));
            space(feed, 10);
            if (titles.length() == 0) {
                feed.addView(text("Aucun manga trouvé.", 16, MUTED, false));
            }
            for (int i = 0; i < titles.length(); i++) {
                JSONObject manga = titles.optJSONObject(i);
                LinearLayout card = box(true);
                touch(card, SURFACE, 16);
                pad(card, 10, 8);
                TextView name = text(manga.optString("title"), 16, INK, true);
                lines(name, 2);
                card.addView(name, share(WRAP));
                card.setOnClickListener(v -> mangaChapters(manga));
                feed.addView(card, size(MATCH, WRAP));
                space(feed, 8);
            }
            showFeed(feed);
        });
    }

    private void mangaChapters(JSONObject manga) {
        busy(body);
        load(Api.json("manga_chapters", "manga", manga.optString("id")), (data, error) -> {
            if (error != null) { message(body, error, () -> mangaChapters(manga)); return; }
            body.removeAllViews();
            LinearLayout feed = box(false);
            pad(feed, 16, 8);
            feed.addView(button("‹  Résultats",PANEL,ACCENT,v->mangaSearch(mangaQuery)));
            space(feed,8);
            feed.addView(text(manga.optString("title"), 21, INK, true));
            space(feed, 10);
            JSONArray chapters = data.optJSONArray("chapters");
            if (chapters.length() == 0) {
                feed.addView(text("Aucun chapitre hébergé en français ou en anglais.", 16, MUTED, false));
            }
            for (int i = 0; i < chapters.length(); i++) {
                JSONObject chapter = chapters.optJSONObject(i);
                LinearLayout card = box(true);
                touch(card, SURFACE, 16);
                pad(card, 12, 8);
                String number = chapter.optString("number");
                String label = number.equals("?") ? "Chapitre" : "Chapitre " + number;
                label+="   ·   "+chapter.optString("language").toUpperCase(java.util.Locale.ROOT);
                card.addView(text(label, 16, INK, true), share(WRAP));
                card.setOnClickListener(v -> openMangaReader(manga,chapter));
                feed.addView(card, size(MATCH, WRAP));
                space(feed, 8);
            }
            showFeed(feed);
        });
    }

    private void openMangaReader(JSONObject manga,JSONObject chapter) {
        Intent intent = new Intent(this, MangaReaderActivity.class);
        intent.putExtra("chapter", chapter.optString("id"));
        intent.putExtra("title", manga.optString("title")+" · Ch. " + chapter.optString("number")+" · "+chapter.optString("language"));
        startActivity(intent);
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
            scroll.setOnScrollChangeListener((v,x,y,oldX,oldY) -> {
                View bg=hero.getChildAt(0);
                if (bg!=null) bg.setTranslationY(Math.min(y,hero.getHeight())*0.24f);
            });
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
        if (android.os.Build.VERSION.SDK_INT >= 31 &&
                getSystemService(android.app.ActivityManager.class).getMemoryClass()>=256 && !isInMultiWindowMode()) {
            ImageView glass=picture(0);
            glass.setRenderEffect(android.graphics.RenderEffect.createBlurEffect(
                    dp(12),dp(12),android.graphics.Shader.TileMode.CLAMP));
            glass.setAlpha(0.33f);
            hero.addView(glass,new FrameLayout.LayoutParams(dp(140),MATCH));
            Api.image(glass,item,360);
        }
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
            ImageView previous = iconButton(R.drawable.back, "Sélection précédente", v -> {
                feature = (feature + items.length() - 1) % items.length();
                feature(hero, items);
            });
            FrameLayout.LayoutParams left = new FrameLayout.LayoutParams(dp(48), dp(48), Gravity.BOTTOM | Gravity.START);
            left.setMargins(dp(12), 0, 0, dp(14));
            previous.setImageDrawable(icon(R.drawable.back, HERO, 24));
            touch(previous, GLOW, 24);
            hero.addView(previous, left);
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
            title.addView(button("Tout voir", BG, ACCENT, v -> grid(home.optJSONArray("episodes"))), size(WRAP, WRAP));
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
            layout.setFocusable(true);
            layout.setOnFocusChangeListener(new View.OnFocusChangeListener() {
                float velocity;
                long last;
                final Runnable frame=new Runnable() {
                    @Override public void run() {
                        if (!layout.isAttachedToWindow()) return;
                        long now=System.nanoTime();
                        float goal=layout.hasFocus()?1.06f:1f;
                        long state=Api.spring(layout.getScaleX(),velocity,goal,(now-last)*1e-9f);
                        last=now;
                        velocity=Float.intBitsToFloat((int)state);
                        float scale=Float.intBitsToFloat((int)(state>>>32));
                        layout.setScaleX(scale);
                        layout.setScaleY(scale);
                        if (velocity!=0 || scale!=goal) layout.postOnAnimation(this);
                    }
                };
                @Override public void onFocusChange(View v,boolean focused) {
                    v.removeCallbacks(frame);
                    last=System.nanoTime();
                    v.postOnAnimation(frame);
                }
            });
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
        private int revealed=-1;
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
            if(index>revealed && index<10){
                enter(card.itemView,index*25);
                revealed=index;
            }else{
                card.itemView.animate().cancel();
                card.itemView.setAlpha(1f);
                card.itemView.setTranslationY(0f);
            }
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
