#!/usr/bin/env bash
# Run from the repository root. Install only under target/vita.
set -euo pipefail
root=$PWD
cd target/vita
download() {
    local url="$1" file="$2" digest="$3"
    if [[ ! -f "$file" ]]; then
        curl --fail --location --retry 2 --output "$file.part" "$url"
        mv "$file.part" "$file"
    fi
    echo "$digest  $file" | sha256sum --check
}
if [[ ! -x "$VITASDK/bin/arm-vita-eabi-gcc" ]]; then
    if [[ "$VITASDK" != "$PWD/vitasdk" || "$(uname -sm)" != "Linux x86_64" ]]; then
        echo 'Définissez VITASDK vers une installation de VitaSDK.' >&2
        exit 1
    fi
    sdk=vitasdk-x86_64-linux-gnu-2026-12-13_17-09-39.tar.bz2
    download "https://github.com/vitasdk/autobuilds/releases/download/sdk-snapshot-20261213.1005.1/$sdk" "$sdk" \
        2b4140236ee5376986a9a76c929906216ff877d7905316e665a9c34a68ae3f06
    tar -xjf "$sdk"
fi
mkdir -p libs
while read -r hash file; do
    download "https://github.com/vitasdk/packages/releases/download/master/$file" "$file" "$hash"
    tar -xJf "$file" -C libs
done < "$root/vita/packages.sha256"

# The prebuilt PIC archive contains R_ARM_BASE_PREL relocations that
# vita-elf-create cannot convert. Build the static library without PIC.
download https://codeload.github.com/akheron/jansson/tar.gz/refs/tags/v2.14 jansson-2.14.tar.gz \
    c739578bf6b764aa0752db9a2fdadcfe921c78f1228c7ec0bb47fa804c55d17b
tar -xzf jansson-2.14.tar.gz
sed -i 's/POSITION_INDEPENDENT_CODE true/POSITION_INDEPENDENT_CODE FALSE/' jansson-2.14/CMakeLists.txt
cmake -S jansson-2.14 -B jbuild -DCMAKE_TOOLCHAIN_FILE="$VITASDK/share/vita.toolchain.cmake" \
    -DCMAKE_POLICY_VERSION_MINIMUM=3.5 -DCMAKE_INSTALL_PREFIX="$PWD/jlib" -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_FLAGS_RELEASE="-O2 -DNDEBUG -fno-pic -fno-pie" \
    -DJANSSON_BUILD_DOCS=OFF -DJANSSON_EXAMPLES=OFF -DJANSSON_WITHOUT_TESTS=ON \
    -DUSE_URANDOM=OFF -DJANSSON_BUILD_SHARED_LIBS=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=OFF
cmake --build jbuild --parallel 4 --target install
