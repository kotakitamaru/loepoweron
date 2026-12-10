# loepoweron

Tray app with the Lviv (LOE) power outage schedule for your group: a popup with today's and
tomorrow's timeline, reminders before the power goes off or comes back, and notifications
when the schedule changes. English and Ukrainian.

Linux, Wayland (KDE Plasma, Hyprland + waybar). Data from [poweron.loe.lviv.ua](https://poweron.loe.lviv.ua/).

## Install

```sh
curl -fsSL https://github.com/kotakitamaru/loepoweron/releases/latest/download/install.sh | sh
```

Installs into your home folder (`~/.local/bin`, an icon and an app-menu entry), no root needed.
Run the same command again to update.

- Start on login: `… | sh -s -- --autostart` (KDE and other XDG desktops).
  On Hyprland add `exec-once = ~/.local/bin/loepoweron tray` to `hyprland.conf`.
- Uninstall: `… | sh -s -- --uninstall`

Needs a tray (built into KDE; the `tray` module in waybar) and a notification daemon
(built into KDE; mako, dunst or swaync on Hyprland).

## Build from source

```sh
sudo dnf install libxkbcommon-devel wayland-devel   # Fedora; Arch: libxkbcommon wayland
cargo run -- tray
```

## Release

Bump `version` in `Cargo.toml`, commit, then `git tag vX.Y.Z && git push --tags`.
GitHub Actions builds the binary and publishes the release.
