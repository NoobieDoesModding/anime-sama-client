package fr.animesama.mobile;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

final class UpdateFlow {
    static void offer(Activity activity, UpdateManager.Release release) {
        if (activity.isFinishing() || activity.isDestroyed()) return;
        String description = release.title + " (" + release.tag + ")";
        if (!release.notes.isEmpty()) description += "\n\n" + release.notes;
        AlertDialog.Builder dialog = new AlertDialog.Builder(activity)
                .setTitle("Mise à jour disponible")
                .setMessage(description);
        dialog.setNeutralButton("GitHub", (d, which) -> openRelease(activity, release.page));
        dialog.setPositiveButton("Télécharger", (d, which) -> download(activity, release));
        dialog.setNegativeButton("Plus tard", null).show();
    }

    private static void download(Activity activity, UpdateManager.Release release) {
        LinearLayout progressLayout = new LinearLayout(activity);
        progressLayout.setOrientation(LinearLayout.VERTICAL);
        float density = activity.getResources().getDisplayMetrics().density;
        progressLayout.setPadding(Math.round(48 * density), Math.round(20 * density),
                Math.round(48 * density), Math.round(12 * density));
        TextView label = new TextView(activity);
        label.setText("Téléchargement de la mise à jour…");
        ProgressBar progress = new ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal);
        progress.setIndeterminate(true);
        progressLayout.addView(label);
        LinearLayout.LayoutParams progressParams = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        progressParams.topMargin = 20;
        progressLayout.addView(progress, progressParams);
        AlertDialog dialog = new AlertDialog.Builder(activity)
                .setTitle("Mise à jour")
                .setView(progressLayout)
                .setCancelable(false)
                .create();
        dialog.show();
        UpdateManager.download(release, activity.getCacheDir(), new UpdateManager.DownloadCallback() {
            @Override public void progress(int percent) {
                if (dialog.isShowing()) {
                    progress.setIndeterminate(false);
                    progress.setProgress(percent);
                    label.setText("Téléchargement : " + percent + " %");
                }
            }
            @Override public void done(java.io.File file, String error) {
                if (dialog.isShowing()) dialog.dismiss();
                if (activity.isFinishing() || activity.isDestroyed()) return;
                if (error != null) {
                    new AlertDialog.Builder(activity).setTitle("Téléchargement impossible")
                            .setMessage(error).setPositiveButton("OK", null).show();
                    return;
                }
                activity.startActivity(new Intent(activity, InstallActivity.class)
                        .putExtra(InstallActivity.EXTRA_APK_PATH, file.getAbsolutePath()));
            }
        });
    }

    private static void openRelease(Activity activity, String page) {
        try {
            Uri uri = Uri.parse(page);
            if (!"https".equals(uri.getScheme()) || !"github.com".equals(uri.getHost())) {
                Toast.makeText(activity, "Lien de release GitHub invalide.", Toast.LENGTH_LONG).show();
                return;
            }
            activity.startActivity(new Intent(Intent.ACTION_VIEW, uri));
        } catch (android.content.ActivityNotFoundException e) {
            Toast.makeText(activity, "Aucun navigateur installé.", Toast.LENGTH_SHORT).show();
        }
    }

    private UpdateFlow() {}
}
