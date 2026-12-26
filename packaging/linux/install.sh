#!/usr/bin/env bash
set -euo pipefail

# User-space installer for MDRune on Linux (no sudo required).
# Usage: ./install.sh [--default]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${XDG_BIN_HOME:-$HOME/.local/bin}"
APP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICON_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps"

mkdir -p "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
install -m 755 "$SCRIPT_DIR/mdrune" "$BIN_DIR/mdrune"
install -m 644 "$SCRIPT_DIR/mdrune.desktop" "$APP_DIR/mdrune.desktop"
install -m 644 "$SCRIPT_DIR/mdrune.svg" "$ICON_DIR/mdrune.svg"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APP_DIR" || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor" || true
fi

if [[ "${1:-}" == "--default" ]] && command -v xdg-mime >/dev/null 2>&1; then
  xdg-mime default mdrune.desktop text/markdown text/x-markdown
  echo "Set MDRune as the default Markdown handler."
fi

echo "Installed MDRune to $BIN_DIR/mdrune"
echo "Make sure $BIN_DIR is in your PATH."
