#!/bin/sh
# Installs or updates loepoweron for the current user from the latest GitHub release:
#   curl -fsSL https://github.com/kotakitamaru/loepoweron/releases/latest/download/install.sh | sh
# Options: ... | sh -s -- --autostart    also start the tray on login (KDE and other XDG desktops)
#          ... | sh -s -- --uninstall    remove everything this script installed
set -eu

URL="${LOEPOWERON_URL:-https://github.com/kotakitamaru/loepoweron/releases/latest/download/loepoweron-linux-x86_64.tar.gz}"
BIN_DIR="$HOME/.local/bin"
DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
AUTOSTART="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/loepoweron.desktop"
BIN="$BIN_DIR/loepoweron"
ICON="$DATA_DIR/icons/hicolor/scalable/apps/loepoweron.svg"
ENTRY="$DATA_DIR/applications/loepoweron.desktop"

uninstall() {
    rm -f "$BIN" "$ICON" "$ENTRY" "$AUTOSTART"
    echo "Removed loepoweron. Settings stay in ~/.config/loepoweron."
}

install_app() {
    [ "$(uname -m)" = x86_64 ] || { echo "Only x86_64 is supported." >&2; exit 1; }

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    echo "Downloading $URL"
    curl -fsSL -o "$tmp/loepoweron.tar.gz" "$URL"
    tar -xzf "$tmp/loepoweron.tar.gz" -C "$tmp"

    install -Dm755 "$tmp/loepoweron/loepoweron" "$BIN"
    install -Dm644 "$tmp/loepoweron/loepoweron.svg" "$ICON"
    mkdir -p "$(dirname "$ENTRY")"
    cat > "$ENTRY" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Power outages
Name[uk]=Відключення світла
Comment=Lviv (LOE) power outage schedule
Comment[uk]=Графік відключень світла у Львові
Exec="$BIN" tray
Icon=loepoweron
Terminal=false
Categories=Utility;
Keywords=power;outage;LOE;світло;відключення;
DESKTOP

    if [ "$1" = true ]; then
        mkdir -p "$(dirname "$AUTOSTART")"
        cp "$ENTRY" "$AUTOSTART"
    fi

    echo "Installed $BIN"
    case ":$PATH:" in
        *":$BIN_DIR:"*) ;;
        *) echo "Note: $BIN_DIR is not on your PATH; the app menu entry works anyway." ;;
    esac
    if [ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ]; then
        echo "Hyprland: to start on login, add to hyprland.conf: exec-once = $BIN tray"
    fi
    if pgrep -x loepoweron >/dev/null 2>&1; then
        echo "Quit the running tray and start it again to use the new version."
    fi
}

main() {
    autostart=false
    for arg in "$@"; do
        case "$arg" in
            --autostart) autostart=true ;;
            --uninstall) uninstall; return ;;
            *) echo "Unknown option: $arg" >&2; exit 1 ;;
        esac
    done
    install_app "$autostart"
}

main "$@"
