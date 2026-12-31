#!/bin/sh
set -e

from=$(cd "$(dirname "$0")" && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
app=$HOME/.local/bin/ferris-code

mkdir -p "$HOME/.local/bin" "$data/applications" "$data/icons"
for program in "$app" "$app-cui"; do
    cp "$from/$(basename "$program")" "$program.new"
    chmod 755 "$program.new"
    mv -f "$program.new" "$program"
done
cp -r "$from/icons/." "$data/icons/"
sed "s|^Exec=.*|Exec=\"$app\"|" "$from/ferris-code.desktop" >"$data/applications/ferris-code.desktop"

if command -v update-desktop-database >/dev/null; then
    update-desktop-database -q "$data/applications" || true
fi

echo "ferris-code is installed for $(id -un). Find it in the menu, or start $app"
echo "In a terminal: $app-cui"

if command -v ldd >/dev/null && ldd "$app" | grep "not found"; then
    echo "These libraries are missing. Install them with the packages of your system."
fi
