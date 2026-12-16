#!/usr/bin/env bash
# Run from the project root. Keep the cross compiler and all its libraries local.
set -euo pipefail
cd target/xbox360
base=$PWD
jobs=${JOBS:-5}
repo() {
    local dir=$1 name=$2 commit=$3
    if [[ ! -e "$dir/.git" ]]; then
        git init -q "$dir"
        git -C "$dir" fetch --depth 1 "https://github.com/xenosworks/$name.git" "$commit"
        git -C "$dir" checkout -q --detach FETCH_HEAD
    fi
    [[ $(git -C "$dir" rev-parse HEAD) == "$commit" ]] || { echo "Unexpected revision in $dir"; exit 1; }
}
repo xsdk xsdk 9e6de98f6b5d737bce0fecd2864edae94bdd2637
repo curl curl-xenon a6b70bd06820e1c625f47fe0e592e08c5daaa6b4
repo mbedtls mbedtls-xenon 591b04adbec4bc5582649601f4407506a610162b
git -C mbedtls submodule update --init --depth 1
export PREFIX="${XSDK_TOOLCHAIN:-$base/toolchain}"
export PATH="$PREFIX/bin:$PATH"
cc="$PREFIX/bin/powerpc-xsdk-elf-"
if [[ ! -f "$PREFIX/powerpc-xsdk-elf/lib/libc.a" && -z "${XSDK_TOOLCHAIN:-}" ]]; then
    # The port is C-only. Stop after GCC's C compiler and the newlib stage.
    sed -e '/^configure_and_make gcc "/,$d' \
        -e 's/--enable-languages=c --without/--disable-werror --disable-lto --disable-checking --enable-languages=c --without/' \
        xsdk/tools/toolchain/build.sh >xsdk/tools/toolchain/build-c.sh
    WORK="$base/work" JOBS="$jobs" CFLAGS='-O1 -g0' CXXFLAGS='-O0 -g0' CFLAGS_FOR_TARGET='-O2 -g0' \
        bash xsdk/tools/toolchain/build-c.sh
fi
make -C xsdk -j"$jobs" TOOLCHAIN="$cc" build/libxsdk.a
cat >toolchain.cmake <<'CMAKE'
include("${CMAKE_CURRENT_LIST_DIR}/xsdk/cmake/xsdk.cmake")
string(REPLACE "-lstdc++ " "" CMAKE_C_LINK_EXECUTABLE "${CMAKE_C_LINK_EXECUTABLE}")
CMAKE
opts=(-DCMAKE_TOOLCHAIN_FILE="$base/toolchain.cmake" -DXSDK_TOOLCHAIN="$PREFIX"
      -DCMAKE_BUILD_TYPE=Release -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_INSTALL_PREFIX="$base/libs")
library() {
    local dir=$1
    shift
    cmake -S "$dir" -B "$dir-build" "${opts[@]}" "$@"
    cmake --build "$dir-build" -j "$jobs"
    cmake --install "$dir-build"
}
fetch() {
    if [[ ! -f "$1" ]]; then
        curl -fLsS --retry 3 "$2" -o "$1.part"
        mv "$1.part" "$1"
    fi
    echo "$3  $1" | sha256sum -c
}
fetch jansson-2.14.tar.gz https://codeload.github.com/akheron/jansson/tar.gz/refs/tags/v2.14 \
    c739578bf6b764aa0752db9a2fdadcfe921c78f1228c7ec0bb47fa804c55d17b
tar xf jansson-2.14.tar.gz
library jansson-2.14 -DJANSSON_BUILD_DOCS=OFF -DJANSSON_BUILD_SHARED_LIBS=OFF -DJANSSON_EXAMPLES=OFF -DJANSSON_WITHOUT_TESTS=ON
library mbedtls -DENABLE_TESTING=OFF -DENABLE_PROGRAMS=OFF
library curl -DMbedTLS_DIR="$base/libs/lib/cmake/MbedTLS"
fetch ffmpeg-6.0.tar.xz https://ffmpeg.org/releases/ffmpeg-6.0.tar.xz \
    57be87c22d9b49c112b6d24bc67d42508660e6b718b3db89c44e47e289137082
tar xf ffmpeg-6.0.tar.xz
cd ffmpeg-6.0
if [[ ! -f ffbuild/config.mak ]]; then
    ./configure --prefix="$base/libs" --enable-cross-compile --target-os=none \
        --arch=ppc --cpu=cell --cross-prefix="$cc" --disable-autodetect --disable-asm \
        --disable-programs --disable-debug --disable-doc --disable-network --disable-everything \
        --disable-avformat --disable-avfilter --disable-avdevice --disable-swresample --disable-swscale \
        --disable-pthreads --disable-runtime-cpudetect --enable-decoder=h264,aac_fixed,webp \
        --enable-static --disable-shared --extra-cflags="-fno-pic -I$base/xsdk/include" \
        --extra-ldflags="-static -nostdlib -T $base/xsdk/src/xsdk.ld" \
        --extra-libs="-Wl,--start-group $base/xsdk/build/libxsdk.a -lc -lm -lgcc -Wl,--end-group"
fi
make -j"$jobs"
make install
