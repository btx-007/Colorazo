#!/usr/bin/env bash
# Installs Colorazo for the current user: programs to ~/.local/lib/colorazo (linked from ~/.local/bin),
# menu entries to ~/.local/share/applications, the icon to the hicolor theme. "Open with" only: the
# .desktop file lists the image types but does not make Colorazo their default program.
# ./install.sh --uninstall removes all of it again (settings in ~/.config stay).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
lib="$HOME/.local/lib/colorazo"
bin="$HOME/.local/bin"
apps="$HOME/.local/share/applications"
icons="$HOME/.local/share/icons/hicolor"

if [ "${1:-}" = "--uninstall" ]; then
  rm -rf "$lib"
  rm -f "$bin/colorazo" "$bin/colorazo-launch" "$bin/colorazo-cli"
  rm -f "$apps/colorazo.desktop" "$apps/colorazo-linked.desktop"
  rm -f "$icons/128x128/apps/colorazo.png" "$icons/256x256/apps/colorazo.png"
  echo "Colorazo removed."
  exit 0
fi

mkdir -p "$lib" "$bin" "$apps" "$icons/128x128/apps" "$icons/256x256/apps"
cp -r "$here/colorazo" "$here/colorazo-launch" "$here/colorazo-cli" "$here/docs" "$here/plugins" "$here/LICENSE.txt" "$lib/"
for p in colorazo colorazo-launch colorazo-cli; do ln -sf "$lib/$p" "$bin/$p"; done
sed "s|^Exec=colorazo |Exec=$lib/colorazo |" "$here/colorazo.desktop" > "$apps/colorazo.desktop"
sed "s|^Exec=colorazo-launch|Exec=$lib/colorazo-launch|" "$here/colorazo-linked.desktop" > "$apps/colorazo-linked.desktop"
cp "$here/icons/colorazo-128.png" "$icons/128x128/apps/colorazo.png"
cp "$here/icons/colorazo-256.png" "$icons/256x256/apps/colorazo.png"
command -v update-desktop-database >/dev/null && update-desktop-database "$apps" || true
echo "Colorazo installed in $lib. The PhotoCraft filter plug-in is in $lib/plugins."