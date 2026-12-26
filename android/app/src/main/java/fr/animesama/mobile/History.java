package fr.animesama.mobile;

import android.net.Uri;
import android.util.AtomicFile;
import android.widget.Toast;
import org.json.JSONObject;
import org.json.JSONException;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Serialize playback, reads and document transfers. The native codec only keeps public metadata. */
final class History {
    private static final ExecutorService DISK = Executors.newSingleThreadExecutor();
    private static String read(InputStream input) throws IOException {
        if (input == null) throw new IOException();
        try (InputStream in = input) {
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) != -1) {
                if (bytes.size() + n > 8 * 1024 * 1024) throw new IOException();
                bytes.write(buf, 0, n);
            }
            return bytes.toString("UTF-8");
        }
    }

    static void update(Screen screen, String play, Uri source, Uri destination, Library.Result result) {
        DISK.execute(() -> {
            AtomicFile file = new AtomicFile(new File(screen.getFilesDir(), Profiles.file(screen,"history.json")));
            try {
                String current;
                try { current = read(file.openRead()); }
                catch (FileNotFoundException missing) { current = ""; }
                String input = Api.json("history", "current", current,
                        "play", play == null ? null : new JSONObject(play),
                        "import", source == null ? null : read(screen.getContentResolver().openInputStream(source)));
                JSONObject data = new JSONObject(new String(Api.request(input), StandardCharsets.UTF_8));
                byte[] backup = data.getString("backup").getBytes(StandardCharsets.UTF_8);
                if (play != null || source != null) {
                    FileOutputStream out = file.startWrite();
                    try {
                        out.write(backup);
                        file.finishWrite(out);
                    } catch (IOException | RuntimeException e) {
                        file.failWrite(out);
                        throw e;
                    }
                }
                if (destination != null) {
                    try (OutputStream out = screen.getContentResolver().openOutputStream(destination, "wt")) {
                        if (out == null) throw new IOException();
                        out.write(backup);
                    }
                }
                screen.runOnUiThread(() -> {
                    if (screen.gone()) return;
                    if (source != null || destination != null)
                        Toast.makeText(screen, source != null ? "Entrées ajoutées · " + data.optInt("added")
                                : "Historique exporté", Toast.LENGTH_SHORT).show();
                    if (result != null) result.accept(data.optJSONArray("titles"), null);
                });
            } catch (IOException | JSONException | RuntimeException e) {
                screen.runOnUiThread(() -> {
                    if (screen.gone()) return;
                    String error = "Historique inaccessible ou sauvegarde invalide.";
                    if (result != null) result.accept(null, error);
                    else Toast.makeText(screen, error, Toast.LENGTH_SHORT).show();
                });
            }
        });
    }
}
