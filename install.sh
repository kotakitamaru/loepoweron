#!/bin/sh
# Installs loepoweron for the current user: binary, icon and app-menu entry.
# Pass --autostart to also start the tray on login (KDE and other XDG desktops).
set -eu
cd "$(dirname "$0")"

cargo install --path . --locked

bin="$HOME/.cargo/bin/loepoweron"
data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm644 assets/loepoweron.svg "$data/icons/hicolor/scalable/apps/loepoweron.svg"

entry="$data/applications/loepoweron.desktop"
mkdir -p "$(dirname "$entry")"
cat > "$entry" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Power outages
Name[uk]=Відключення світла
Comment=Lviv (LOE) power outage schedule
Comment[uk]=Графік відключень світла у Львові
Exec=$bin tray
Icon=loepoweron
Terminal=false
Categories=Utility;
Keywords=power;outage;LOE;світло;відключення;
DESKTOP

if [ "${1:-}" = --autostart ]; then
    autostart="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
    mkdir -p "$autostart"
    cp "$entry" "$autostart/"
fi

echo "Installed $bin and the app-menu entry."
