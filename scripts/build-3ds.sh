#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
build="$PWD/target/3ds"
mkdir -p "$build/romfs" dist
# The default isolated SDK avoids changing an existing Wii U installation.
export DEVKITPRO="${N3DS_SDK:-$build/opt/devkitpro}"
export DEVKITARM="$DEVKITPRO/devkitARM"
export PATH="$DEVKITARM/bin:$DEVKITPRO/tools/bin:$PATH"
libs="$DEVKITPRO/portlibs/3ds"
if [[ ! -f "$build/codec/lib/libavcodec.a" || ! -x "$DEVKITARM/bin/arm-none-eabi-gcc" ||
    3ds/dependencies.sh -nt "$build/deps.stamp" || 3ds/packages.sha256 -nt "$build/deps.stamp" ]]; then
    bash 3ds/dependencies.sh
    touch "$build/deps.stamp"
fi
if [[ -z "${PYTHON:-}" ]] && ! python3 -c 'import PIL' 2>/dev/null && command -v uv >/dev/null; then
    py=(uv run --with pillow)
else
    py=("${PYTHON:-python3}")
fi
"${py[@]}" wiiu/font.py >"$build/font.h"
install -m 644 "${N3DS_CA_BUNDLE:-/etc/ssl/certs/ca-certificates.crt}" "$build/romfs/cacert.pem"
ffmpeg -v error -y -f lavfi -i testsrc2=size=400x224:rate=20:duration=5 \
    -f lavfi -i sine=frequency=440:sample_rate=48000:duration=5 \
    -c:v libx264 -profile:v baseline -crf 30 -g 100 -c:a aac -b:a 64k -f mpegts "$build/demo.ts"
arm-none-eabi-gcc -std=gnu11 -O3 -Wall -Wextra -Werror -ffunction-sections -fdata-sections \
    -march=armv6k -mtune=mpcore -mfloat-abi=hard -mfpu=vfp -mword-relocations -mtp=soft \
    -D__3DS__ -DDEMO_PATH='"target/3ds/demo.ts"' -Iwiiu -I"$build" -I"$build/codec/include" \
    -I"$libs/include" -I"$DEVKITPRO/libctru/include" -specs=3dsx.specs \
    3ds/*.c wiiu/{client,catalogue,history,hls,media,network,offline,manga}.c \
    -L"$build/codec/lib" -L"$libs/lib" -L"$DEVKITPRO/libctru/lib" \
    -Wl,-z,noexecstack -Wl,--start-group -lcurl -lmbedtls -lmbedx509 -lmbedcrypto -lz -ljansson -lavcodec -lavutil \
    -lctru -lm -lc -Wl,--end-group -o "$build/client.elf"
smdhtool --create "Anime-Sama" "Catalogue et lecteur vidéo" "Anime-Sama Client" \
    assets/icons/3ds-icon.png "$build/client.smdh"
3dsxtool "$build/client.elf" dist/Anime-Sama.3dsx --smdh="$build/client.smdh" --romfs="$build/romfs"

# Keep the SD package small and ship the corresponding sources separately.
stage=$(mktemp -d "$build/package.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
app="$stage/3ds/Anime-Sama"
mkdir -p "$app/licenses"
install -m 644 dist/Anime-Sama.3dsx "$app/"
sed 's|../assets/3ds-preview.png|3ds-preview.png|' 3ds/README.md >"$app/README.md"
install -m 644 assets/3ds-preview.png "$app/"
install -m 644 assets/OFL.txt "$app/licenses/Lato.txt"
install -m 644 wiiu/Kotatsu-GPL-3.0.txt "$app/licenses/"
install -m 644 assets/bebas/OFL.txt "$app/licenses/Bebas-Neue.txt"
install -m 644 "$build/ffmpeg-6.0/COPYING.LGPLv2.1" "$app/licenses/FFmpeg.txt"
(cd "$stage" && zip -qr Anime-Sama-3DS.zip 3ds)
zip -q "$stage/Anime-Sama-3DS-sources.zip" 3ds/*.{c,h,sh,sha256,md} scripts/build-3ds.sh \
    scripts/kotatsu-mangadex.py wiiu/MANGA.md wiiu/Kotatsu-GPL-3.0.txt \
    wiiu/{client,catalogue,history,hls,media,network,offline,manga}.c wiiu/{app,draw,themes,kotatsu,stb_image}.h wiiu/font.py \
    assets/{icons/3ds-icon.png,anime-sama-icon.png,3ds-preview.png,Lato-Bold.ttf,OFL.txt,bebas/{BebasNeue-Regular.ttf,OFL.txt}} \
    target/3ds/ffmpeg-6.0.tar.xz
mv "$stage"/*.zip dist/
(cd dist && sha256sum Anime-Sama.3dsx Anime-Sama-3DS{,-sources}.zip >Anime-Sama-3DS.sha256)
