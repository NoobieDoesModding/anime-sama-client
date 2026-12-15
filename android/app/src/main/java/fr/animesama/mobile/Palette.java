package fr.animesama.mobile;

import android.content.Context;
import android.content.res.Configuration;
import android.graphics.Color;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.util.LinkedHashMap;

/** IDs are persisted, independently of the order in the gallery. */
final class Palette {
    static final int AUTO = 0, LIGHT = 1, DARK = 2;
    private static final LinkedHashMap<Integer, Palette> palettes = new LinkedHashMap<>();
    final int id, background, surface, panel, ink, muted, accent, hero, glow;
    final String name, hint;
    final boolean dark;

    private Palette(JSONObject item) throws JSONException {
        id = item.getInt("id");
        name = item.getString("name");
        hint = item.getString("hint");
        dark = item.getBoolean("dark");
        background = Color.parseColor(item.getString("background"));
        surface = Color.parseColor(item.getString("surface"));
        panel = Color.parseColor(item.getString("panel"));
        ink = Color.parseColor(item.getString("ink"));
        muted = Color.parseColor(item.getString("muted"));
        accent = Color.parseColor(item.getString("accent"));
        hero = Color.parseColor(item.getString("hero"));
        glow = Color.parseColor(item.getString("glow"));
    }

    // Only accessed by activities on the main thread.
    static void load(Context context) {
        if (!palettes.isEmpty()) return;
        try (BufferedReader input = new BufferedReader(new InputStreamReader(
                context.getAssets().open("palettes.json"), java.nio.charset.StandardCharsets.UTF_8))) {
            StringBuilder json = new StringBuilder();
            String line;
            while ((line = input.readLine()) != null) json.append(line);
            JSONArray items = new JSONArray(json.toString());
            for (int i = 0; i < items.length(); i++) {
                Palette palette = new Palette(items.getJSONObject(i));
                palettes.put(palette.id, palette);
            }
        } catch (IOException | JSONException e) {
            throw new IllegalStateException("Palettes introuvables", e);
        }
    }

    static Iterable<Palette> all() { return palettes.values(); }

    static int preference(Context context) {
        int id = context.getSharedPreferences("settings", 0).getInt("theme", AUTO);
        return palettes.containsKey(id) ? id : AUTO;
    }

    static Palette resolve(int id, Configuration config) {
        boolean night = (config.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        return palettes.get(id == AUTO ? (night ? DARK : LIGHT) : id);
    }
}
