#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
ndk="${ANDROID_NDK_HOME:?Définis ANDROID_NDK_HOME vers le NDK Android}"
bin="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
out=android/app/build/generated/rust
build_abi() {
    local abi="$1" target="$2" compiler="$3" key="${2//-/_}"
    local cc="$bin/${compiler}23-clang"
    test -x "$cc" || { echo "Compilateur introuvable : $cc" >&2; exit 1; }
    env "CC_$key=$cc" "AR_$key=$bin/llvm-ar" "CARGO_TARGET_${key^^}_LINKER=$cc" \
        cargo build --locked --release --manifest-path android/native/Cargo.toml \
        --target-dir target/android --target "$target" --jobs "${CARGO_BUILD_JOBS:-4}"
    mkdir -p "$out/$abi"
    cp "target/android/$target/release/libanime_sama_android.so" "$out/$abi/"
}
build_abi x86_64 x86_64-linux-android x86_64-linux-android
build_abi arm64-v8a aarch64-linux-android aarch64-linux-android
build_abi armeabi-v7a armv7-linux-androideabi armv7a-linux-androideabi
build_abi x86 i686-linux-android i686-linux-android
