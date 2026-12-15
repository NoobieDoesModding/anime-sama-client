#!/usr/bin/env bash
# Build and sign a single APK for Android 6+ with a persistent, local key.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?Définis ANDROID_HOME vers le SDK Android}"
tools="$ANDROID_HOME/build-tools/35.0.0"
if [[ -x android/gradlew ]]; then
    android/gradlew -p android :app:assembleRelease
else
    gradle -p android :app:assembleRelease
fi

keydir="${ANIME_SAMA_KEY_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/anime-sama-android}"
keystore="$keydir/release.p12"
password="$keydir/password"
if [[ ! -e "$keystore" && ! -e "$password" ]]; then
    (
        umask 077
        mkdir -p "$keydir"
        openssl rand -hex 32 > "$password"
        keytool -genkeypair -keystore "$keystore" -storetype PKCS12 \
            -storepass:file "$password" -alias anime-sama -keyalg RSA -keysize 3072 \
            -validity 12000 -dname "CN=AnimeSama Android"
    )
fi
if [[ ! -s "$keystore" || ! -s "$password" ]]; then
    echo "La clé de signature est incomplète dans $keydir. Restaure les deux fichiers." >&2
    exit 1
fi

mkdir -p dist
out=dist/Anime-Sama-Android.apk
"$tools/apksigner" sign --ks "$keystore" --ks-pass "file:$password" \
    --v1-signing-enabled true --v4-signing-enabled false --out "$out" \
    android/app/build/outputs/apk/release/app-release-unsigned.apk
"$tools/apksigner" verify --verbose --min-sdk-version 23 "$out"
"$tools/zipalign" -c -P 16 4 "$out"
"$tools/aapt" dump badging "$out" | grep -E "^(package:|sdkVersion:|targetSdkVersion:|native-code:)"
(cd dist && sha256sum Anime-Sama-Android.apk > Anime-Sama-Android.apk.sha256)
