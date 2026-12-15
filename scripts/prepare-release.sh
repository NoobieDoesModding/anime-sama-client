#!/usr/bin/env bash
# Stage only public assets. Never upload or include the private Win7 DLL.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
[[ -n "$version" ]]
grep -Fq "versionName '$version'" android/app/build.gradle
grep -Fq "<key>CFBundleShortVersionString</key><string>${version%%-*}</string>" ios/Info-modern.plist

assets=(anime-sama Anime-Sama-Windows-x64.zip Anime-Sama-Windows-7-x64-update.zip
        Anime-Sama-Android.apk Anime-Sama-iOS16-arm64-unsigned.ipa)
(
    cd dist
    sha256sum --check anime-sama.sha256 Anime-Sama-Android.apk.sha256 Anime-Sama-iOS16-arm64-unsigned.ipa.sha256
    for name in Anime-Sama-Windows-{x64,7-x64-update}.zip; do
        awk -v file="$name" '$2==file' SHA256SUMS | sha256sum --check -
    done
    [[ $(unzip -Z1 Anime-Sama-Windows-7-x64-update.zip) == $'anime-sama.exe\nLato-OFL.txt\nBebas-Neue-OFL.txt' ]]
)
mkdir -p target/releases
out=$(mktemp -d "target/releases/$version.XXXXXXXX")
for name in "${assets[@]}"; do
    cp "dist/$name" "$out/"
done
printf 'Dossier local des %d fichiers pour GitHub Releases\n%s/%s\n' "${#assets[@]}" "$PWD" "$out"
