#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
build="$PWD/target/vita"
export VITASDK="${VITASDK:-$build/vitasdk}"
export PATH="$VITASDK/bin:$PATH"
mkdir -p "$build" dist
libs="$build/libs"
if [[ ! -f "$build/jlib/lib/libjansson.a" || ! -f "$build/libs/lib/libcurl.a" ||
    ! -x "$VITASDK/bin/arm-vita-eabi-gcc" || vita/packages.sha256 -nt "$build/deps.stamp" ||
    vita/dependencies.sh -nt "$build/deps.stamp" ]]; then
    bash vita/dependencies.sh
    touch "$build/deps.stamp"
fi
if [[ -z "${PYTHON:-}" ]] && ! python3 -c "import PIL" 2>/dev/null && command -v uv >/dev/null; then
    uv run --with pillow wiiu/font.py >"$build/font.h"
else
    "${PYTHON:-python3}" wiiu/font.py >"$build/font.h"
fi
install -m 644 "${VITA_CA_BUNDLE:-/etc/ssl/certs/ca-certificates.crt}" "$build/cacert.pem"
ffmpeg -v error -y -f lavfi -i testsrc2=size=640x360:rate=24:duration=5 \
    -f lavfi -i sine=frequency=440:sample_rate=48000:duration=5 \
    -c:v libx264 -profile:v main -crf 30 -g 120 -c:a aac -b:a 64k -f mpegts "$build/demo.ts"
arm-vita-eabi-gcc -std=gnu11 -O3 -Wall -Wextra -Werror -ffunction-sections -fdata-sections \
    -DDEMO_PATH='"target/vita/demo.ts"' -Iwiiu -I"$build" -I"$build/jlib/include" -I"$libs/include" \
    -Wl,-q,--gc-sections,-T,vita/space.ld vita/*.c wiiu/{client,catalogue,history,hls,media,network,offline,manga}.c \
    -L"$build/jlib/lib" -L"$libs/lib" -Wl,--start-group -lcurl -lmbedtls -lmbedx509 -lmbedcrypto -lz -lzstd \
    -ljansson -lwebpdecoder -lfaad -lpthread -lm -lc \
    -lSceAppMgr_stub -lSceVideodec_stub -lSceAudio_stub -lSceDisplay_stub -lSceCtrl_stub -lSceTouch_stub \
    -lSceRtc_stub -lSceSysmem_stub -lSceKernelThreadMgr_stub -lSceKernelModulemgr_stub \
    -lSceIofilemgr_stub -lSceProcessmgr_stub -lSceLibKernel_stub -lSceNet_stub \
    -lSceNetCtl_stub -lSceSysmodule_stub -Wl,--end-group -o "$build/client.elf"
cd "$build"
vita-elf-create client.elf client.velf
vita-make-fself -s client.velf eboot.bin
vita-mksfoex -s TITLE_ID=ANSM00001 -s APP_VER=01.30 "Anime-Sama" param.sfo
vita-pack-vpk -s param.sfo -b eboot.bin -a ../../assets/icons/vita-icon.png=sce_sys/icon0.png \
    -a ../../wiiu/Kotatsu-GPL-3.0.txt=Kotatsu-GPL-3.0.txt \
    -a cacert.pem=cacert.pem -a ../../assets/OFL.txt=Lato.txt \
    -a ../../assets/bebas/OFL.txt=Bebas.txt -a ../../wiiu/FAAD2-GPL-2.0.txt=FAAD2-GPL-2.0.txt \
    Anime-Sama.vpk
mv Anime-Sama.vpk ../../dist/
(cd ../../dist && sha256sum Anime-Sama.vpk > Anime-Sama.vpk.sha256)
