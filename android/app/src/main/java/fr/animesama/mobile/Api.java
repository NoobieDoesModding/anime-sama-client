package fr.animesama.mobile;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.os.Handler;
import android.os.Looper;
import android.util.LruCache;
import android.widget.ImageView;

import org.json.JSONException;
import org.json.JSONObject;

import java.io.IOException;
import java.lang.ref.WeakReference;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Network and image decoding run off the UI thread, including on Android 6. */
final class Api {
    static { System.loadLibrary("anime_sama_android"); }
    static native long spring(float value, float velocity, float target, float dt);
    static native String setSite(String input);
    static native long beginSkip(int mal, int number, boolean intro, boolean outro);
    static native long skipTarget(long session, long positionMs, long durationMs);
    static native void endSkip(long session);
    static native void downloadUpdate(String digest, String path, UpdateManager.Progress callback) throws IOException;
    static native byte[] request(String input) throws IOException;
    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    private static final ExecutorService DATA = pool(3);
    private static final ExecutorService ART = pool(3);
    private static final LruCache<String, Bitmap> CACHE = new LruCache<String, Bitmap>(
            (int) Math.min(Runtime.getRuntime().maxMemory() / 8, 20 * 1024 * 1024)) {
        @Override protected int sizeOf(String key, Bitmap value) { return value.getAllocationByteCount(); }
    };

    private static ExecutorService pool(int n) {
        return Executors.newFixedThreadPool(n, task -> new Thread(null, task, "AnimeSama", 3 << 20));
    }

    interface Result { void accept(JSONObject data, String error); }

    static String json(String op, Object... pairs) {
        try {
            JSONObject obj = new JSONObject().put("op", op);
            for (int i = 0; i < pairs.length; i += 2) obj.put((String) pairs[i], pairs[i+1]);
            return obj.toString();
        } catch (JSONException e) { throw new IllegalArgumentException(e); }
    }

    static void load(String input, Result result) {
        DATA.execute(() -> {
            try {
                byte[] raw = request(input);
                JSONObject data = new JSONObject(new String(raw, StandardCharsets.UTF_8));
                MAIN.post(() -> result.accept(data, null));
            } catch (IOException | JSONException e) {
                MAIN.post(() -> result.accept(null, e.getMessage()));
            }
        });
    }

    static void image(ImageView view, JSONObject title, int width) {
        String url = title.isNull("image") ? "" : title.optString("image");
        String key = (width > 540 ? "large:" : "small:") + url;
        // An off-screen holder may have been rebound while its artwork was queued.
        cancelImage(view);
        Bitmap cached = CACHE.get(key);
        view.setImageBitmap(cached);
        if (cached != null || url.isEmpty()) return;
        WeakReference<ImageView> ref = new WeakReference<>(view);
        view.setTag(ref);
        ART.execute(() -> {
            if (ref.get() == null) return;
            Bitmap bitmap = CACHE.get(key);
            if (bitmap == null) {
                try {
                    byte[] data = request(json("artwork", "url", url));
                    BitmapFactory.Options opts = new BitmapFactory.Options();
                    opts.inJustDecodeBounds = true;
                    BitmapFactory.decodeByteArray(data, 0, data.length, opts);
                    if (opts.outWidth <= 0 || opts.outHeight <= 0) return;
                    opts.inSampleSize = 1;
                    while (opts.outWidth / opts.inSampleSize > width * 1.5 ||
                            opts.outHeight / opts.inSampleSize > width * 2) opts.inSampleSize *= 2;
                    opts.inJustDecodeBounds = false;
                    bitmap = BitmapFactory.decodeByteArray(data, 0, data.length, opts);
                    if (bitmap == null) return;
                    CACHE.put(key, bitmap);
                } catch (IOException ignored) { return; }
            }
            Bitmap image = bitmap;
            MAIN.post(() -> {
                ImageView dest = ref.get();
                if (dest != null) dest.setImageBitmap(image);
            });
        });
    }

    static void cancelImage(ImageView view) {
        if (view.getTag() instanceof WeakReference<?> ref) ref.clear();
        view.setTag(null);
    }

    static void clearImages() { CACHE.evictAll(); }
}
