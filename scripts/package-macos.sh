#!/usr/bin/env bash
# Builds dist/Colorazo-<version>-macos.zip: an unsigned Colorazo.app (BUILD_PLAN §12, Phase 10).
# Runs on macOS (GitHub CI). Needs cargo-bundle (`cargo install cargo-bundle`).
#
# cargo-bundle makes Colorazo.app from the colorazo binary and the [package.metadata.bundle] section of
# crates/colorazo-app/Cargo.toml. The other programs go next to it in Contents/MacOS: colorazo-launch finds
# colorazo next to itself, and Help > User Guide looks for docs/user-guide.html next to the program.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' Cargo.toml | head -n1)

cargo build --release -p colorazo-launch -p colorazo-cli
cargo build --release -p colorazo-filter --target wasm32-unknown-unknown
(cd crates/colorazo-app && cargo bundle --release)

app=target/release/bundle/osx/Colorazo.app
cp target/release/colorazo-launch target/release/colorazo-cli "$app/Contents/MacOS/"
mkdir -p "$app/Contents/MacOS/docs" "$app/Contents/Resources/plugins"
cp docs/user-guide.html "$app/Contents/MacOS/docs/"
cp target/wasm32-unknown-unknown/release/colorazo_filter.wasm "$app/Contents/Resources/plugins/"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"

mkdir -p dist
(cd target/release/bundle/osx && ditto -c -k --keepParent Colorazo.app "../../../../dist/Colorazo-$version-macos.zip")
echo "built dist/Colorazo-$version-macos.zip"