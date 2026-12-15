package fr.animesama.mobile;

import fr.animesama.mobile.BuildConfig;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.view.ViewGroup;
import android.view.Gravity;
import android.widget.FrameLayout;
import android.widget.ProgressBar;
import android.widget.Toast;

import androidx.core.content.FileProvider;

import java.io.File;

public final class InstallActivity extends Activity {
    static final String EXTRA_APK_PATH = "apk_path";
    private static final int REQUEST_INSTALL_PERMISSION = 1;
    private File apk;
    private boolean launched;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        ProgressBar progress = new ProgressBar(this);
        progress.setIndeterminate(true);
        FrameLayout root = new FrameLayout(this);
        root.addView(progress, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER));
        setContentView(root);
        String path = getIntent().getStringExtra(EXTRA_APK_PATH);
        try {
            File updates = new File(getCacheDir(), "updates").getCanonicalFile();
            apk = path == null ? null : new File(path).getCanonicalFile();
            if (apk == null || !updates.equals(apk.getParentFile()) ||
                    !"Anime-Sama-Android.apk".equals(apk.getName()) || !apk.isFile()) {
                throw new java.io.IOException("Fichier APK de mise à jour introuvable.");
            }
            android.content.pm.PackageInfo info = getPackageManager().getPackageArchiveInfo(apk.getPath(), 0);
            if (info == null || !getPackageName().equals(info.packageName) ||
                    info.versionCode <= BuildConfig.VERSION_CODE)
                throw new java.io.IOException("Ce paquet ne correspond pas à une version plus récente.");
        } catch (java.io.IOException e) {
            apk = null;
            Toast.makeText(this, e.getMessage(), Toast.LENGTH_LONG).show();
            finish();
        }
    }

    @Override protected void onResume() {
        super.onResume();
        if (launched || apk == null) return;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !getPackageManager().canRequestPackageInstalls()) {
            launched = true;
            Intent permission = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:" + getPackageName()));
            try {
                startActivityForResult(permission, REQUEST_INSTALL_PERMISSION);
            } catch (ActivityNotFoundException e) {
                Toast.makeText(this, "Autorise l’installation d’applications inconnues dans les paramètres.",
                        Toast.LENGTH_LONG).show();
                finish();
            }
            return;
        }
        install();
    }

    @Override protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQUEST_INSTALL_PERMISSION) return;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && getPackageManager().canRequestPackageInstalls()) {
            install();
        } else {
            Toast.makeText(this, "Autorisation d’installation non accordée.", Toast.LENGTH_LONG).show();
            finish();
        }
    }

    private void install() {
        launched = true;
        Uri uri = FileProvider.getUriForFile(this, BuildConfig.APPLICATION_ID + ".provider", apk);
        Intent installer = new Intent(Intent.ACTION_VIEW);
        installer.setDataAndType(uri, "application/vnd.android.package-archive");
        installer.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            startActivity(installer);
            finish();
        } catch (ActivityNotFoundException e) {
            Toast.makeText(this, "Aucun installateur de paquets disponible.", Toast.LENGTH_LONG).show();
            finish();
        }
    }
}
