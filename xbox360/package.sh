#!/usr/bin/env bash
# Called from the project root after the XEX has been linked.
set -euo pipefail
build="$PWD/target/xbox360"
stage=$(mktemp -d "$build/package.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
app="$stage/Anime-Sama"
mkdir -p "$app/licenses"
install -m 644 dist/Anime-Sama.xex "$app/default.xex"
install -m 644 assets/icons/xbox360-icon.png "$app/icon.png"
install -m 644 xbox360/README.md "$app/"
install -m 644 assets/OFL.txt "$app/licenses/Lato.txt"
install -m 644 wiiu/Kotatsu-GPL-3.0.txt "$app/licenses/"
install -m 644 assets/bebas/OFL.txt "$app/licenses/Bebas-Neue.txt"
install -m 644 "$build/xsdk/LICENSE" "$app/licenses/xsdk.txt"
install -m 644 "$build/xsdk/THIRD_PARTY_NOTICES.md" "$app/licenses/"
install -m 644 "$build/curl/COPYING" "$app/licenses/curl.txt"
install -m 644 "$build/mbedtls/LICENSE" "$app/licenses/mbedtls.txt"
install -m 644 "$build/jansson-2.14/LICENSE" "$app/licenses/jansson.txt"
install -m 644 "$build/ffmpeg-6.0/COPYING.LGPLv2.1" "$app/licenses/FFmpeg.txt"
(cd "$stage" && zip -qr Anime-Sama-Xbox360.zip Anime-Sama)
zip -q "$stage/Anime-Sama-Xbox360-sources.zip" xbox360/*.{c,sh,md} scripts/build-xbox360.sh \
    scripts/kotatsu-mangadex.py wiiu/MANGA.md wiiu/Kotatsu-GPL-3.0.txt \
    3ds/{codec.c,codec.h,playback.c} wiiu/{client,catalogue,history,hls,media,network,offline,manga}.c \
    wiiu/{app,draw,tv,layouts,presentation,themes,kotatsu,stb_image}.h wiiu/font.py wiiu/tests/catalogue.c \
    assets/{icons/xbox360-icon.png,anime-sama-icon.png,Lato-Bold.ttf,OFL.txt,bebas/{BebasNeue-Regular.ttf,OFL.txt}} \
    target/xbox360/{jansson-2.14.tar.gz,ffmpeg-6.0.tar.xz}
mv "$stage"/*.zip dist/
(cd dist && sha256sum Anime-Sama.xex Anime-Sama-Xbox360{,-sources}.zip >Anime-Sama-Xbox360.sha256)
