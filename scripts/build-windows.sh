#!/usr/bin/env bash
# Linux -> Windows x64. Run from a nightly Rust toolchain with rust-src.
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-win7-windows-gnu
work="$PWD/target/windows"
mkdir -p "$work" dist

fetch() {
    local file="$work/$1.zip" url=$2 hash=$3
    if ! echo "$hash  $file" | sha256sum --check --status; then
        curl --fail --location --retry 3 "$url" -o "$file.part"
        echo "$hash  $file.part" | sha256sum --check
        mv "$file.part" "$file"
    fi
}
modern=https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip
legacy=https://github.com/mpvnet-player/mpv.net/releases/download/v6.0.4.0-stable/mpv.net-v6.0.4.0-stable.zip
fetch modern "$modern" 8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce
fetch legacy "$legacy" f5a64b9ee0768329b5eac98778d553fe6d069b151798108309d66f376bf1fb19

# Link against the older API so that the same executable loads with either DLL.
unzip -op "$work/legacy.zip" libmpv-2.dll > "$work/libmpv-2.dll"
{
    printf 'LIBRARY libmpv-2.dll\nEXPORTS\n'
    llvm-readobj --coff-exports "$work/libmpv-2.dll" | awk '/  Name: mpv_/ {print $2}'
} > "$work/mpv.def"
x86_64-w64-mingw32-dlltool -d "$work/mpv.def" -l "$work/libmpv.dll.a"
cargo -Z build-std=std,panic_abort rustc --bin anime-sama --locked --release \
    --target "$target" --target-dir target -- -L "native=$work" \
    -C link-arg=-Wl,--major-subsystem-version,6,--minor-subsystem-version,1
x86_64-w64-mingw32-strip -o "$work/anime-sama.exe" "target/$target/release/anime-sama.exe"
llvm-readobj --coff-imports "$work/anime-sama.exe" > "$work/imports.txt"
if grep -iE 'api-ms-win-core-path|bcryptprimitives|mpv_get_time_ns|WaitOnAddress' "$work/imports.txt"; then
    echo "Import incompatible avec Windows 7." >&2
    exit 1
fi

package() {
    local name=$1 edition=$2 folder="$work/$1"
    mkdir -p "$folder"
    cp "$work/anime-sama.exe" "$folder/"
    cp assets/OFL.txt "$folder/Lato-OFL.txt"
    cp assets/bebas/OFL.txt "$folder/Bebas-Neue-OFL.txt"
    unzip -op "$work/$edition.zip" libmpv-2.dll > "$folder/libmpv-2.dll"
    cp scripts/windows-lisez-moi.txt "$folder/LISEZ-MOI.txt"
    local files=(anime-sama.exe libmpv-2.dll LISEZ-MOI.txt Lato-OFL.txt Bebas-Neue-OFL.txt)
    if [[ $edition == modern ]]; then
        unzip -op "$work/modern.zip" LICENSE.LGPL > "$folder/LICENSE.LGPL"
        files+=(LICENSE.LGPL)
        printf '\nWindows 10 et 11 x64. Lecteur libmpv 0.42.0 (LGPL).\n%s\n' "$modern" >> "$folder/LISEZ-MOI.txt"
    else
        cat >> "$folder/LISEZ-MOI.txt" <<INFO

Édition expérimentale pour Windows 7 SP1 x64 à jour.
Le runtime C universel de Microsoft (KB2999226 ou version ultérieure) est nécessaire.
https://support.microsoft.com/help/2999226
La compatibilité sur une machine Windows 7 physique reste à confirmer.
Le lecteur date de 2023 et ne reçoit plus les correctifs de sécurité récents.
Utilisez l'édition standard sur Windows 10 et 11.
Cette archive est destinée à un usage personnel. Ne la redistribuez pas.
Le composant FFmpeg de cette DLL est compilé avec --enable-nonfree.
libmpv v0.36.0-103-g455487bd (shinchiro, 16 août 2023), extrait de
$legacy
INFO
    fi
    # Always make a fresh archive so a rebuild cannot include stale files.
    (cd "$folder" && zip -q -6 - "${files[@]}") > "$work/$name.zip"
    unzip -tq "$work/$name.zip"
    mv "$work/$name.zip" dist/
}
package Anime-Sama-Windows-x64 modern
package Anime-Sama-Windows-7-x64-experimental legacy
(cd dist && sha256sum Anime-Sama-Windows-{x64,7-x64-experimental}.zip > SHA256SUMS)
