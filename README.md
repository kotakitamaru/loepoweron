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
(built into KDE; mako, dunst or swaync on Hyprland). See [Limitations](#limitations) for
supported systems.

## How it works

- **Data.** The schedule comes from the same JSON API the LOE site uses
  (`api.loe.lviv.ua`): one item for today, one for tomorrow (empty until published). Each is a
  short text like "Група 1.2. Електроенергії немає з 17:00 до 20:00." that the app parses.
  Nothing is stored locally besides your settings; the LOE site keeps its own archive
  (`loepoweron history` reads it).
- **Tray.** `loepoweron tray` stays running: it fetches the schedule every few minutes (Settings →
  Updates), shows the current state as its icon (amber dot: power on, ring: off, grey: no
  schedule) and tooltip, and sends notifications. Only one tray runs; starting it again opens
  the popup.
- **Popup.** Clicking the icon starts a separate, short-lived popup process: a Wayland overlay
  (layer-shell) placed next to the click. It fetches fresh data when it opens and closes on Esc
  or a click outside. Settings open in the same popup from the tray menu.
- **Notifications.** Reminders a set number of minutes before the power goes off or comes back
  (back-to-back outages, also across midnight, count as one), and a notification when a
  published schedule changes or tomorrow's appears — for your group, all groups, or never.
  Clicking one opens the popup. They go through the standard desktop notification service
  (D-Bus).
- **Settings** (language, accent colour, group, notifications, refresh interval) are saved in
  `~/.config/loepoweron/config.toml`; the tray picks up changes within a second.

## Limitations

- **Linux on Wayland only**, with a compositor that supports layer-shell: KDE Plasma, Hyprland,
  Sway and other wlroots compositors. Not GNOME (no layer-shell, and no tray without an
  extension), not X11, not Windows or macOS.
- **x86_64 with glibc.** Not ARM, not musl distros like Alpine. NixOS needs `nix-ld`.
- **LOE (Lviv region) only**, groups 1.1–6.2. If LOE changes the wording of the schedule text,
  the app can't read it until it is updated.
- **Changes are noticed only while the tray runs.** The first fetch after start is the baseline,
  so changes made while it was off aren't reported. Restarting the tray inside a reminder
  window may repeat that reminder.
- **No automatic updates.** Re-run the install command to update.
- The popup doesn't refresh while it stays open, and opens on the screen the compositor picks,
  which may not be the one with the tray on multi-monitor setups.
- Test notifications from Settings don't open the popup when clicked (they're sent by the
  short-lived popup process, not the tray).
- The interface is in English and Ukrainian; command-line output is English only.

## Build from source

```sh
sudo dnf install libxkbcommon-devel wayland-devel   # Fedora; Arch: libxkbcommon wayland
cargo run -- tray
```

## Release

Bump `version` in `Cargo.toml`, commit, then `git tag vX.Y.Z && git push --tags`.
GitHub Actions builds the binary and publishes the release.
