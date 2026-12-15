package fr.animesama.mobile;

import android.os.Handler;
import android.os.Looper;
import org.json.JSONException;
import org.json.JSONObject;

import java.io.File;
import java.io.IOException;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;


final class UpdateManager {
    private static final String APK_NAME = "Anime-Sama-Android.apk";
    private static final ExecutorService IO = Executors.newSingleThreadExecutor(
            task -> new Thread(null, task, "AnimeSamaUpdate", 3 << 20));
    private static final Handler MAIN = new Handler(Looper.getMainLooper());

    static final class Release {
        final String tag, title, notes, page, digest;
        Release(JSONObject obj) throws JSONException {
            tag = obj.getString("tag");
            title = "Anime-Sama";
            notes = obj.getString("notes");
            page = obj.getString("page");
            digest = obj.getString("sha256");
        }
    }

    interface Progress { void progress(int percent); }
    interface CheckCallback { void done(Release release, String error); }
    interface DownloadCallback {
        void progress(int percent);
        void done(File file, String error);
    }

    static void check(CheckCallback callback) {
        Api.load(Api.json("updates"), (data, error) -> {
            if (error != null) { callback.done(null, error); return; }
            try {
                JSONObject release = data.optJSONObject("release");
                callback.done(release == null ? null : new Release(release), data.optString("error", null));
            } catch (JSONException e) {
                callback.done(null, "Réponse GitHub invalide.");
            }
        });
    }

    static void download(Release release, File cache, DownloadCallback callback) {
        IO.execute(() -> downloadFile(release, cache, callback));
    }

    private static void downloadFile(Release release, File cache, DownloadCallback callback) {
        File temporary = null;
        try {
            File directory = new File(cache, "updates");
            if (!directory.isDirectory() && !directory.mkdirs())
                throw new IOException("Impossible de préparer le dossier de téléchargement.");
            temporary = new File(directory, "anime-sama.apk.part");
            File target = new File(directory, APK_NAME);
            Api.downloadUpdate(release.digest, temporary.getAbsolutePath(),
                    percent -> MAIN.post(() -> callback.progress(percent)));
            if (target.exists() && !target.delete())
                throw new IOException("Impossible de remplacer l’ancien fichier téléchargé.");
            if (!temporary.renameTo(target))
                throw new IOException("Impossible de finaliser le téléchargement.");
            File downloaded = target;
            MAIN.post(() -> callback.done(downloaded, null));
        } catch (IOException e) {
            String error = e.getMessage() == null ? "Erreur inconnue." : e.getMessage();
            if (temporary != null && temporary.exists() && !temporary.delete())
                error += " Le fichier temporaire n’a pas pu être supprimé.";
            String errorMessage = error;
            MAIN.post(() -> callback.done(null, errorMessage));
        }
    }

    private UpdateManager() {}
}
