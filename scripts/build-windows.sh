#!/usr/bin/env bash
# Linux -> Windows 10/11 x64 with stable Rust, MinGW-w64 and LLVM.
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
work="$PWD/target/windows"
name=Anime-Sama-Windows-x64
folder="$work/$name"
mkdir -p "$folder" dist

url=https://github.com/mpv-player/mpv/releases/download/v0.42.0/libmpv-v0.42.0-x86_64-w64-mingw32-lgpl.zip
hash=8e5f77430efc53ef175804ba6618527e3af0448a0dcabf04d3cc72659d1a6fce
archive="$work/modern.zip"
if ! echo "$hash  $archive" | sha256sum --check --status; then
    curl --fail --location --retry 3 "$url" -o "$archive.part"
    echo "$hash  $archive.part" | sha256sum --check
    mv "$archive.part" "$archive"
fi

# Use the import library and DLL from the same libmpv release.
unzip -op "$archive" libmpv.dll.a > "$work/libmpv.dll.a"
printf '1 ICON "%s"\n' "$PWD/assets/anime-sama-icon.ico" > "$work/anime-sama.rc"
llvm-windres -I "$PWD" -O coff "$work/anime-sama.rc" "$work/anime-sama-icon.o"
cargo rustc --bin anime-sama --locked --release --target "$target" --target-dir target -- \
    -L "native=$work" -C link-arg="$work/anime-sama-icon.o"
x86_64-w64-mingw32-strip -o "$folder/anime-sama.exe" "target/$target/release/anime-sama.exe"

unzip -op "$archive" libmpv-2.dll > "$folder/libmpv-2.dll"
unzip -op "$archive" LICENSE.LGPL > "$folder/LICENSE.LGPL"
cp assets/OFL.txt "$folder/Lato-OFL.txt"
cp assets/bebas/OFL.txt "$folder/Bebas-Neue-OFL.txt"
cp assets/anime-sama-icon.ico "$folder/anime-sama.ico"
cp scripts/windows-lisez-moi.txt "$folder/LISEZ-MOI.txt"
printf '\nWindows 10 et 11 x64. Lecteur libmpv 0.42.0 (LGPL).\n%s\n' "$url" >> "$folder/LISEZ-MOI.txt"

# Always make a fresh archive so a rebuild cannot include stale files.
files=(anime-sama.exe anime-sama.ico libmpv-2.dll LISEZ-MOI.txt Lato-OFL.txt Bebas-Neue-OFL.txt LICENSE.LGPL)
(cd "$folder" && zip -q -6 - "${files[@]}") > "$work/$name.zip"
unzip -tq "$work/$name.zip"
mv "$work/$name.zip" dist/
(cd dist && sha256sum "$name.zip" > SHA256SUMS)
