#!/usr/bin/env bash
# Produce an unsigned, device-only PoC. No certificates are read or installed.
set -euo pipefail
cd "$(dirname "$0")/.."
if (( $# )); then
    echo "usage: $0" >&2
    exit 2
fi
min=16.0
sdk=26.0
export IPHONEOS_DEPLOYMENT_TARGET="$min"
export CARGO_TARGET_DIR="$PWD/target/ios"
lib="$CARGO_TARGET_DIR/aarch64-apple-ios/release/libanime_sama_ios.a"
mkdir -p dist "$CARGO_TARGET_DIR"
tmp=$(mktemp -d "$CARGO_TARGET_DIR/package.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
app="$tmp/Payload/AnimeSama.app"
mkdir -p "$app"
cp ios/Info.plist "$app/Info.plist"
cp -R "ios/Assets.xcassets" "$app/Assets.xcassets"
cp "ios/Assets.xcassets/AppIcon.appiconset/icon-1024.png" "$app/AppIcon.png"
cp assets/themes/theme*@3x.png "$app/"
cp assets/Lato-Bold.ttf assets/bebas/BebasNeue-Regular.ttf "$app/"
cp assets/OFL.txt "$app/Lato-OFL.txt"
cp assets/bebas/OFL.txt "$app/Bebas-Neue-OFL.txt"
cp assets/anime-sama-logo.png "$app/Brand.png"
bin="$app/AnimeSama"
out="$PWD/dist/Anime-Sama-iOS${min%.*}-arm64-unsigned.ipa"
build() {
    cargo build --manifest-path ios/Cargo.toml --release --locked --target aarch64-apple-ios
}
case "$(uname -s)" in
Darwin)
    SDKROOT=$(xcrun --sdk iphoneos --show-sdk-path)
    export SDKROOT
    version=$(xcrun --sdk iphoneos --show-sdk-version)
    if (( ${version%%.*} < 26 )); then
        echo "Sélectionnez un SDK iPhoneOS 26 ou plus récent." >&2; exit 1
    fi
    build
    xcrun --sdk iphoneos clang -arch arm64 -miphoneos-version-min="$min" -isysroot "$SDKROOT" \
        -Wl,-dead_strip -Wl,-u,_main "$lib" -lobjc -framework Foundation -framework UIKit \
        -framework AVFoundation -framework AVKit -o "$bin"
    xcrun otool -l "$bin" >"$tmp/headers"
    grep -Eq "^[[:space:]]*(version|minos) ${min%.*}\.0(\.0)?$" "$tmp/headers" || {
        echo 'Le SDK a relevé la cible minimale. Vérifiez la version de Xcode.' >&2; exit 1;
    }
    ;;
Linux)
    # Freestanding Clang headers for ring, plus a small, explicit list of
    # device imports. This is a link experiment, not an Apple SDK validation.
    export SDKROOT="$PWD/ios/link" CRATE_CC_NO_DEFAULTS=1
    export CC_aarch64_apple_ios=clang AR_aarch64_apple_ios=llvm-ar
    export CFLAGS_aarch64_apple_ios="-ffreestanding -DRING_CORE_NOSTDLIBINC=1 -target arm64-apple-ios$min"
    export C_INCLUDE_PATH="$SDKROOT"
    build
    ld64.lld -arch arm64 -platform_version ios "$min" "$sdk" -dead_strip -no_adhoc_codesign \
        -no_fixup_chains -o "$bin" "$lib" ios/link/*.tbd
    llvm-objdump --macho --private-headers "$bin" >"$tmp/headers"
    grep -Eq "^[[:space:]]*(version|minos) ${min%.*}\.0$" "$tmp/headers"
    ;;
*) echo 'macOS ou Linux requis' >&2; exit 1;;
esac
chmod 755 "$bin"
(cd "$tmp" && zip -q -r package.ipa Payload)
unzip -tq "$tmp/package.ipa"
mv "$tmp/package.ipa" "$out"
(cd dist && shasum -a 256 "$(basename "$out")" >"$(basename "$out").sha256")
echo "$out"
