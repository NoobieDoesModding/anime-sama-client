package fr.animesama.mobile;

import android.content.res.ColorStateList;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.*;

import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;

public final class SettingsActivity extends Screen {
    private TextView updateStatus;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        LinearLayout root = box(false);
        LinearLayout header = box(true);
        pad(header, 12, 8);
        header.addView(iconButton(R.drawable.back, "Retour", v -> finish()), size(48, 48));
        space(header, 10);
        header.addView(text("Réglages", 24, INK, true), share(48));
        root.addView(header, size(MATCH, WRAP));

        ScrollView scroll = new ScrollView(this);
        scroll.setId(android.R.id.list);
        LinearLayout settings = box(false);
        pad(settings, 16, 12);
        scroll.addView(settings, MATCH, WRAP);
        root.addView(scroll, new LinearLayout.LayoutParams(MATCH, 0, 1));

        settings.addView(text("Apparence", 20, INK, true));
        space(settings, 4);
        settings.addView(text(themeMode == Palette.AUTO ? "Suit le thème du système" :
                palette.hint, 14, MUTED, false));
        space(settings, 14);
        gallery(settings);
        space(settings, 24);

        settings.addView(text("Site Anime-Sama", 20, INK, true));
        EditText address = new EditText(this);
        address.setTextColor(INK);
        address.setSingleLine(true);
        address.setInputType(android.text.InputType.TYPE_CLASS_TEXT
                | android.text.InputType.TYPE_TEXT_VARIATION_URI);
        address.setText(siteUrl);
        address.setSelectAllOnFocus(true);
        settings.addView(address, size(MATCH, WRAP));
        LinearLayout actions = box(true);
        actions.addView(button("Enregistrer", ACCENT, ON_ACCENT,
                v -> saveSite(address, address.getText().toString())), share(48));
        space(actions, 8);
        actions.addView(button("Rétablir", PANEL, INK,
                v -> saveSite(address, DEFAULT_SITE)), share(48));
        settings.addView(actions, size(MATCH, WRAP));
        space(settings, 24);

        settings.addView(text("Lecture", 20, INK, true));
        space(settings, 10);
        LinearLayout credits = box(false);
        credits.setBackground(rounded(SURFACE, 18));
        pad(credits, 14, 12);
        credits.addView(text("Saut automatique lorsque les repères AniSkip correspondent à la vidéo.",
                14, MUTED, false));
        addSkipOption(credits, "Passer l’intro", "skip_intro");
        addSkipOption(credits, "Passer l’outro", "skip_outro");
        settings.addView(credits, size(MATCH, WRAP));
        space(settings, 24);

        settings.addView(text("Mises à jour", 20, INK, true));
        space(settings, 10);
        LinearLayout updates = box(false);
        updates.setBackground(rounded(SURFACE, 18));
        pad(updates, 14, 12);
        updates.addView(text("Recherche quotidienne des nouvelles versions publiées sur GitHub.",
                14, MUTED, false));
        CheckBox automatic = new CheckBox(this);
        automatic.setText("Vérifier automatiquement");
        automatic.setTextColor(INK);
        automatic.setMinHeight(dp(48));
        automatic.setButtonTintList(ColorStateList.valueOf(ACCENT));
        automatic.setChecked(getSharedPreferences("settings", 0).getBoolean("auto_updates", true));
        automatic.setOnCheckedChangeListener((button, checked) ->
                getSharedPreferences("settings", 0).edit().putBoolean("auto_updates", checked).apply());
        updates.addView(automatic, size(MATCH, WRAP));
        updates.addView(button("Vérifier maintenant", PANEL, ACCENT, v -> checkUpdates()), size(MATCH, WRAP));
        settings.addView(updates, size(MATCH, WRAP));
        updateStatus = text("", 14, MUTED, false);
        pad(updateStatus, 2, 10);
        settings.addView(updateStatus, size(MATCH, WRAP));
        content(root);
    }

    private void saveSite(EditText address, String value) {
        String url = Api.setSite(value);
        if (url == null) {
            address.setError("Saisis un domaine HTTPS sans chemin.");
            return;
        }
        siteUrl = url;
        getSharedPreferences("settings", 0).edit().putString("site", url).apply();
        address.setError(null);
        address.setText(url);
        Toast.makeText(this, "Site enregistré", Toast.LENGTH_SHORT).show();
    }

    private void addSkipOption(LinearLayout parent, String title, String key) {
        CheckBox option = new CheckBox(this);
        option.setText(title);
        option.setTextColor(INK);
        option.setMinHeight(dp(48));
        option.setButtonTintList(ColorStateList.valueOf(ACCENT));
        option.setChecked(getSharedPreferences("settings", 0).getBoolean(key, true));
        option.setOnCheckedChangeListener((button, checked) ->
                getSharedPreferences("settings", 0).edit().putBoolean(key, checked).apply());
        parent.addView(option, size(MATCH, WRAP));
    }

    private void gallery(LinearLayout parent) {
        float scale = getResources().getConfiguration().fontScale;
        int columns = width() >= 640 * scale ? 4 : width() >= 300 * scale ? 2 : 1;
        // Preserve the landscape's 2:1 crop after margins, gutters and card padding.
        int cardWidth = (width() - 32 - (columns - 1) * 12) / columns;
        int height = Math.min(110, (cardWidth - 12) / 2);
        ArrayList<LinearLayout> cards = new ArrayList<>();
        cards.add(card(Palette.AUTO, "Automatique", height));
        for (Palette palette : Palette.all()) cards.add(card(palette.id, palette.name, height));
        for (int i = 0; i < cards.size(); i += columns) {
            if (i != 0) space(parent, 12);
            LinearLayout row = box(true);
            row.setBaselineAligned(false);
            for (int j = 0; j < columns; j++) {
                if (j != 0) space(row, 12);
                row.addView(i + j < cards.size() ? cards.get(i + j) : new Space(this), share(WRAP));
            }
            parent.addView(row, size(MATCH, WRAP));
        }
    }

    private LinearLayout card(int id, String label, int height) {
        boolean active = id == themeMode;
        LinearLayout card = box(false);
        GradientDrawable base = rounded(active ? PANEL : SURFACE, 18);
        if (active) base.setStroke(dp(2), ACCENT);
        card.setBackground(new RippleDrawable(ColorStateList.valueOf(withAlpha(INK, 36)),
                base, rounded(0xffffffff, 18)));
        pad(card, 6, 6);
        ImageView art = picture(12);
        try (InputStream stream = getAssets().open("theme" + id + "@3x.png")) {
            art.setImageDrawable(Drawable.createFromStream(stream, null));
        } catch (IOException ignored) { /* The label remains usable without the preview. */ }
        card.addView(art, size(MATCH, height));
        TextView name = text(label, 15, active ? ACCENT : INK, true);
        name.setPadding(dp(6), dp(8), dp(6), dp(4));
        if (active) name.setCompoundDrawables(null, null, icon(R.drawable.checked, ACCENT, 18), null);
        card.addView(name, size(MATCH, WRAP));
        card.setSelected(active);
        card.setFocusable(true);
        card.setContentDescription(label);
        card.setOnClickListener(v -> {
            if (active) return;
            getSharedPreferences("settings", 0).edit().putInt("theme", id).apply();
            recreate();
        });
        return card;
    }

    private void checkUpdates() {
        updateStatus.setText("Recherche en cours…");
        UpdateManager.check((release, error) -> {
            if (gone()) return;
            if (error != null) {
                updateStatus.setText("Échec de la vérification : " + error);
            } else if (release == null) {
                updateStatus.setText("Aucune mise à jour disponible.");
            } else {
                updateStatus.setText("Version " + release.tag + " disponible.");
                UpdateFlow.offer(this, release);
            }
        });
    }
}
