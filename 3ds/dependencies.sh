#!/usr/bin/env bash
# Local devkitPro toolchain for Linux. Do not modify the system pacman database.
set -euo pipefail
root=$PWD
cd target/3ds
if [[ "$DEVKITPRO" == "$PWD/opt/devkitpro" ]]; then
    while read -r hash file; do
        dir=""
        if [[ "$file" == *-x86_64.pkg.* ]]; then dir=linux/x86_64/; fi
        if [[ ! -f "$file" ]]; then
            curl -fsSL --retry 2 -A 'pacman/7.1.0 (Linux x86_64) libalpm/16.0.0' \
              "https://pkg.devkitpro.org/packages/$dir$file" -o "$file.part"
            mv "$file.part" "$file"
        fi
        echo "$hash  $file" | sha256sum -c
        bsdtar -xf "$file" opt
    done < "$root/3ds/packages.sha256"
fi
# Build only H.264, AAC and WebP. No FFmpeg networking, CLI or GPL codecs.
if [[ ! -f ffmpeg-6.0.tar.xz ]]; then
    curl -fsSL --retry 2 https://ffmpeg.org/releases/ffmpeg-6.0.tar.xz -o ffmpeg-6.0.tar.xz.part
    mv ffmpeg-6.0.tar.xz.part ffmpeg-6.0.tar.xz
fi
echo '57be87c22d9b49c112b6d24bc67d42508660e6b718b3db89c44e47e289137082  ffmpeg-6.0.tar.xz' | sha256sum -c
tar xf ffmpeg-6.0.tar.xz
cd ffmpeg-6.0
flags="-march=armv6k -mtune=mpcore -mfloat-abi=hard -mfpu=vfp -mword-relocations -mtp=soft"
./configure --prefix="$root/target/3ds/codec" --enable-cross-compile --target-os=none \
    --arch=arm --cpu=mpcore --cross-prefix=arm-none-eabi- --disable-autodetect \
    --disable-programs --disable-debug --disable-doc --disable-network --disable-everything \
    --disable-avformat --disable-avfilter --disable-avdevice --disable-swresample --disable-swscale \
    --disable-pthreads --disable-runtime-cpudetect --disable-neon --disable-armv6t2 --disable-vfpv3 \
    --enable-decoder=h264,aac_fixed,webp --enable-static --disable-shared \
    --extra-cflags="$flags -O3 -fomit-frame-pointer -D__3DS__ -I$DEVKITPRO/libctru/include -Wno-error=implicit-function-declaration -Wno-error=incompatible-pointer-types -Wno-error=int-conversion" \
    --extra-ldflags="$flags -specs=3dsx.specs -L$DEVKITPRO/libctru/lib" --extra-libs=-lctru
make -j4
make install
