#!/usr/bin/env bash
# Everything required at runtime is embedded in the RPX (and the Aroma bundle).
set -euo pipefail
cd "$(dirname "$0")/.."
export DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
export DEVKITPPC="${DEVKITPPC:-$DEVKITPRO/devkitPPC}"
export PATH="$DEVKITPPC/bin:$DEVKITPRO/tools/bin:$PATH"
mkdir -p target/wiiu dist

libs="${WIIU_PORTLIBS:-$DEVKITPRO/portlibs}"
if [[ ! -f "$libs/wiiu/lib/libcurl.a" ]]; then
    # Also support a local, unprivileged cache of devkitPro packages.
    if [[ ! -d target/wiiu/deps ]]; then
        echo "Installez les portlibs devkitPro indiquées dans wiiu/README.md." >&2
        exit 1
    fi
    (
        cd target/wiiu/deps
        sha256sum -c ../../../wiiu/packages.sha256
        while read -r hash file; do
            bsdtar -xf "$file" opt
        done < ../../../wiiu/packages.sha256
    )
    libs=target/wiiu/deps/opt/devkitpro/portlibs
fi
if [[ -z "${PYTHON:-}" ]] && ! python3 -c "import PIL" 2>/dev/null && command -v uv >/dev/null; then
    uv run --with pillow wiiu/font.py >target/wiiu/font.h
else
    "${PYTHON:-python3}" wiiu/font.py >target/wiiu/font.h
fi
install -m 644 "${WIIU_CA_BUNDLE:-/etc/ssl/certs/ca-certificates.crt}" target/wiiu/cacert.pem
# Offline calibration clip, encoded once during the build.
ffmpeg -v error -y -f lavfi -i testsrc2=size=480x270:rate=24:duration=5 \
    -f lavfi -i sine=frequency=440:sample_rate=48000:duration=5 \
    -c:v libx264 -crf 30 -g 120 -c:a aac -b:a 64k -f mpegts target/wiiu/demo.ts

powerpc-eabi-gcc -std=gnu11 -O3 -Wall -Wextra -Werror -mcpu=750 -meabi -mhard-float \
    -DESPRESSO -D__WIIU__ -ffunction-sections -fdata-sections -Itarget/wiiu \
    -I"$DEVKITPRO/wut/include" -I"$libs/wiiu/include" -I"$libs/ppc/include" \
    -specs="$DEVKITPRO/wut/share/wut.specs" wiiu/*.c \
    -L"$DEVKITPRO/wut/lib" -L"$libs/wiiu/lib" -L"$libs/ppc/lib" \
    -lcurl -lmbedtls -lmbedx509 -lmbedcrypto -lbrotlidec -lbrotlicommon -lz \
    -ljansson -lwebpdecoder -lfaad -lwut -lm -o target/wiiu/Anime-Sama.elf
elf2rpl target/wiiu/Anime-Sama.elf dist/Anime-Sama.rpx
wuhbtool dist/Anime-Sama.rpx dist/Anime-Sama.wuhb --name="Anime-Sama" \
    --short-name="Anime-Sama" --author="Anime-Sama Client" --icon=assets/icons/wiiu-icon.png
package=$(mktemp -d target/wiiu/package.XXXXXX)
trap 'rm -rf "$package"' EXIT
mkdir -p "$package/wiiu/apps" "$package/source/"{scripts,wiiu/tests,assets/bebas}
cp dist/Anime-Sama.wuhb "$package/wiiu/apps/"
cp dist/Anime-Sama.rpx wiiu/README.md wiiu/FAAD2-GPL-2.0.txt "$package/"
cp wiiu/*.[ch] wiiu/font.py wiiu/packages.sha256 wiiu/README.md wiiu/FAAD2-GPL-2.0.txt "$package/source/wiiu/"
cp wiiu/tests/*.c "$package/source/wiiu/tests/"
cp wiiu/MANGA.md wiiu/Kotatsu-GPL-3.0.txt "$package/"
cp scripts/build-wiiu.sh scripts/kotatsu-mangadex.py "$package/source/scripts/"
cp assets/{anime-sama-icon.png,Lato-Bold.ttf,OFL.txt} "$package/source/assets/"
mkdir -p "$package/source/assets/icons"
cp assets/icons/wiiu-icon.png "$package/source/assets/icons/"
cp assets/bebas/{BebasNeue-Regular.ttf,OFL.txt} "$package/source/assets/bebas/"
output="$PWD/dist/Anime-Sama-WiiU.zip"
(cd "$package" && zip -qr bundle.zip wiiu Anime-Sama.rpx README.md FAAD2-GPL-2.0.txt source)
mv "$package/bundle.zip" "$output"
