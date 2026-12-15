package fr.animesama.mobile;

import android.content.Context;
import android.os.Build;

import androidx.media3.datasource.okhttp.OkHttpDataSource;

import java.io.IOException;
import java.io.InputStream;
import java.security.cert.CertificateException;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;

import okhttp3.OkHttpClient;
import okhttp3.tls.HandshakeCertificates;

/** Keep certificate and hostname verification enabled on old Android versions.
 * ISRG Root X1 isn't part of stock Marshmallow's trust store.
 * https://letsencrypt.org/certs/isrgrootx1.pem */
final class VideoNetwork {
    private static OkHttpClient shared;

    static OkHttpDataSource.Factory factory(Context context) {
        if (shared == null) {
            OkHttpClient.Builder builder = new OkHttpClient.Builder()
                    .followSslRedirects(false)
                    .addInterceptor(chain -> {
                        if (!chain.request().isHttps()) throw new IOException("HTTPS requis.");
                        return chain.proceed(chain.request());
                    });
            if (Build.VERSION.SDK_INT <= 25) {
                try (InputStream input = context.getResources().openRawResource(R.raw.isrgrootx1)) {
                    X509Certificate root = (X509Certificate) CertificateFactory.getInstance("X.509")
                            .generateCertificate(input);
                    HandshakeCertificates trust = new HandshakeCertificates.Builder()
                            .addPlatformTrustedCertificates()
                            .addTrustedCertificate(root).build();
                    builder.sslSocketFactory(trust.sslSocketFactory(), trust.trustManager());
                } catch (CertificateException | IOException e) {
                    // Fall back to the system trust store.
                }
            }
            shared = builder.build();
        }
        return new OkHttpDataSource.Factory(shared);
    }
}
