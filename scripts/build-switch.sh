#!/usr/bin/env bash
# Install switch-dev, switch-curl, switch-ffmpeg and switch-jansson with devkitPro.
set -euo pipefail
cd "$(dirname "$0")/.."
export DEVKITPRO="${DEVKITPRO:-/opt/devkitpro}"
export PATH="$DEVKITPRO/devkitA64/bin:$DEVKITPRO/tools/bin:$PATH"
build=target/switch
libs="${SWITCH_PORTLIBS:-$DEVKITPRO/portlibs/switch}"
mkdir -p "$build" dist
python3 wiiu/font.py >"$build/font.h"
ffmpeg -v error -y -f lavfi -i testsrc2=size=480x270:rate=24:duration=5 \
    -f lavfi -i sine=sample_rate=48000:duration=5 -c:v libx264 -profile:v baseline -crf 30 \
    -g 120 -c:a aac -b:a 64k -f mpegts "$build/demo.ts"
rustc --edition=2024 --crate-type=lib --emit=obj -O --target=aarch64-unknown-none -Cpanic=abort -Crelocation-model=pic src/console_motion.rs -o "$build/motion.o"
aarch64-none-elf-gcc -DRUST_MOTION "$build/motion.o" -O3 -std=gnu11 -Wall -Wextra -Werror -D__SWITCH__ \
    -DDEMO_PATH='"target/switch/demo.ts"' -march=armv8-a+crc+crypto -mtune=cortex-a57 \
    -fPIE -ffunction-sections -fdata-sections -Iwiiu -I3ds -I"$build" \
    -I"$DEVKITPRO/libnx/include" -I"$libs/include" -specs="$DEVKITPRO/libnx/switch.specs" \
    switch/main.c 3ds/{codec,playback}.c wiiu/{client,catalogue,history,hls,media,network,offline,manga}.c \
    -L"$libs/lib" -L"$DEVKITPRO/libnx/lib" -Wl,--start-group \
    -lcurl -ljansson -lavcodec -lswresample -lavutil -ldav1d -lbz2 -lz -lnx -lm \
    -Wl,--end-group -o "$build/client.elf"
nacptool --create Anime-Sama Anime-Sama 1.3.0 "$build/client.nacp"
elf2nro "$build/client.elf" dist/Anime-Sama.nro --icon="assets/icons/switch.jpg" --nacp="$build/client.nacp"
