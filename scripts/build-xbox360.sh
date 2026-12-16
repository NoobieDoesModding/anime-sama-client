#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
build="$PWD/target/xbox360"
mkdir -p "$build" dist
sdk="$build/xsdk"
libs="$build/libs"
if [[ ! -s "$libs/lib/libavcodec.a" || ! -s "$sdk/build/libxsdk.a" ||
      xbox360/dependencies.sh -nt "$build/libs.done" ]]; then
    bash xbox360/dependencies.sh
    touch "$build/libs.done"
fi
cc="${XSDK_TOOLCHAIN:-$build/toolchain}/bin/powerpc-xsdk-elf-"
if [[ -z "${PYTHON:-}" ]] && ! python3 -c 'import PIL' 2>/dev/null && command -v uv >/dev/null; then
    py=(uv run --with pillow)
else
    py=("${PYTHON:-python3}")
fi
"${py[@]}" wiiu/font.py "$build/icon.png" >"$build/font.h"
install -m 644 "${XBOX360_CA_BUNDLE:-/etc/ssl/certs/ca-certificates.crt}" "$build/cacert.pem"
ffmpeg -v error -y -f lavfi -i testsrc2=size=640x360:rate=24:duration=5 \
    -f lavfi -i sine=frequency=440:sample_rate=48000:duration=5 \
    -c:v libx264 -profile:v baseline -crf 30 -g 120 -c:a aac -b:a 64k -f mpegts "$build/demo.ts"

"${cc}gcc" -std=gnu17 -O2 -Wall -Wextra -Werror -fno-pic -mcpu=cell \
    -DDEMO_PATH='"target/xbox360/demo.ts"' -Iwiiu -I3ds -I"$build" -I"$libs/include" -I"$sdk/include" \
    -static -nostdlib -T "$sdk/src/xsdk.ld" xbox360/*.c 3ds/{codec,playback}.c \
    wiiu/{client,catalogue,history,hls,media,network}.c -L"$libs/lib" -Wl,--start-group \
    -lcurl -lmbedtls -lmbedx509 -lmbedcrypto -ljansson -lavcodec -lavutil \
    "$sdk/build/libxsdk.a" -lc -lm -lgcc -Wl,--end-group -o "$build/client.elf"
"${cc}objdump" -d "$build/client.elf" | python3 "$sdk/tools/xenia_scan.py"
python3 "$sdk/tools/elf2xex.py" --title-id 0x41534D41 --title-name Anime-Sama \
    "$build/client.elf" dist/Anime-Sama.xex
bash xbox360/package.sh
