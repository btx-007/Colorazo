#!/usr/bin/env bash
# Builds dist/colorazo-<version>-linux-x64.tar.gz (BUILD_PLAN §12, Phase 10): the programs, the user guide,
# the PhotoCraft filter plug-in, icons, two .desktop files and install.sh (per-user install into ~/.local).
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\([0-9.]*\)"/\1/p' Cargo.toml | head -n1)
name="colorazo-$version-linux-x64"

cargo build --release -p colorazo-app -p colorazo-launch -p colorazo-cli
cargo build --release -p colorazo-filter --target wasm32-unknown-unknown

out="target/package/$name"
rm -rf "$out"
mkdir -p "$out/docs" "$out/plugins" "$out/icons"
cp target/release/colorazo target/release/colorazo-launch target/release/colorazo-cli "$out/"
cp docs/user-guide.html "$out/docs/"
cp target/wasm32-unknown-unknown/release/colorazo_filter.wasm "$out/plugins/"
cp packaging/icons/colorazo-128.png packaging/icons/colorazo-256.png "$out/icons/"
cp packaging/linux/colorazo.desktop packaging/linux/colorazo-linked.desktop packaging/linux/install.sh "$out/"
cp LICENSE "$out/LICENSE.txt"
chmod +x "$out/install.sh" "$out/colorazo" "$out/colorazo-launch" "$out/colorazo-cli"

mkdir -p dist
tar -C target/package -czf "dist/$name.tar.gz" "$name"
echo "built dist/$name.tar.gz"