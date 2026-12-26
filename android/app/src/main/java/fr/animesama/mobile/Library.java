package fr.animesama.mobile;

import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteOpenHelper;
import android.database.sqlite.SQLiteDatabase;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

final class Library extends SQLiteOpenHelper {
    private static final java.util.Map<String,Library> stores=new java.util.HashMap<>();
    private static final ExecutorService DISK = Executors.newSingleThreadExecutor();

    private Library(Context context,String file) { super(context, file, null, 1); }
    @Override public void onCreate(SQLiteDatabase db) {
        db.execSQL("CREATE TABLE titles(slug TEXT UNIQUE NOT NULL, data TEXT NOT NULL)");
    }
    @Override public void onUpgrade(SQLiteDatabase db, int from, int to) {
        throw new UnsupportedOperationException();
    }

    interface Result { void accept(JSONArray titles, String error); }

    // Serialize writes and reads so going back immediately after a tap sees the change.
    static void read(Screen screen, JSONObject change, boolean add, Result result) {
        String file=Profiles.file(screen,"watchlist.db");
        DISK.execute(() -> {
            try {
                Library instance=stores.get(file);
                if(instance==null){
                    instance=new Library(screen.getApplicationContext(),file);
                    stores.put(file,instance);
                }
                SQLiteDatabase db = instance.getWritableDatabase();
                if (change != null) {
                    String slug = change.optString("slug");
                    if (add) {
                        ContentValues row = new ContentValues();
                        row.put("slug", slug);
                        row.put("data", change.toString());
                        db.insertOrThrow("titles", null, row);
                    } else db.delete("titles", "slug=?", new String[]{slug});
                }
                JSONArray titles = new JSONArray();
                try (Cursor cursor = db.rawQuery("SELECT data FROM titles ORDER BY rowid DESC", null)) {
                    while (cursor.moveToNext()) titles.put(new JSONObject(cursor.getString(0)));
                }
                screen.runOnUiThread(() -> result.accept(titles, null));
            } catch (RuntimeException | JSONException e) {
                screen.runOnUiThread(() -> result.accept(null, "Impossible d’accéder à ta liste."));
            }
        });
    }
}
