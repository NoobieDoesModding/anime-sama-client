#!/usr/bin/env bash
# Build the standalone UPnP AV server for the host, without desktop dependencies.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --manifest-path tv/Cargo.toml --target-dir tv/target --release --locked
mkdir -p dist
install -m 755 tv/target/release/anime-sama-tv dist/anime-sama-tv
(cd dist && sha256sum anime-sama-tv > anime-sama-tv.sha256)
