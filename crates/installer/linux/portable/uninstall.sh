#!/bin/sh
set -e

data=${XDG_DATA_HOME:-$HOME/.local/share}

rm -f "$HOME/.local/bin/ferris-code" "$HOME/.local/bin/ferris-code-cui" "$data/applications/ferris-code.desktop"
rm -f "$data"/icons/hicolor/*/apps/ferris-code.png "$data"/icons/hicolor/*/apps/ferris-code.svg

if command -v update-desktop-database >/dev/null; then
    update-desktop-database -q "$data/applications" || true
fi

echo "ferris-code is removed. Your settings and sessions are still there."
