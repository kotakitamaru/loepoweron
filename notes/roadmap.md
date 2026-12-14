# Roadmap

1. CLI: fetch + parse schedule, remember group, poll, show history. ✓
2. Tray icon + small window with schedule, group picker. ✓
3. Notifications + settings. ← next, see `notes/notifications-plan.md`

## Decisions

- Blocking `reqwest` (no async runtime) — a polling thread is enough.
- History: no local storage, read from the site's archive on demand (2.4 MB menu).
- Tray: `ksni` (pure-Rust StatusNotifierItem over D-Bus, native on KDE; no GTK).
  Icon is a drawn circle: red = off now, green = on, gray = unknown. Tooltip shows today's outages.
- Popup: `iced` + `iced_layershell` (wlr-layer-shell, works on KWin and Hyprland), a separate
  process (`loepoweron popup --x --y`) toggled by tray click. Full-screen transparent surface
  (exclusive_zone 0, so it avoids panels/bars) with the card placed under the click point;
  click outside or Esc closes it. egui was dropped: no layer-shell support.
- Multi-monitor: click x is global, card is clamped to the active output. Not handled yet.
- The tray re-reads config every minute, so a group picked in the window shows up there.
- Config (selected group): TOML in the platform config dir.
- Times as minutes since midnight (`24:00` must be representable).

## Build notes

- Needs `libxkbcommon-devel wayland-devel` (Fedora) to build; runtime only needs the libs.
- `winit-core`/`winit-common` pinned to `0.31.0-beta.2` in Cargo.lock: beta.5 breaks
  `iced_exdevtools` 0.19.1 (non-exhaustive `NativeKeyCode`). Don't `cargo update` them blindly.
- iced renderer: `wgpu` (needed for the transparent popup surface; softbuffer/tiny-skia is
  Xrgb-only on Wayland, so transparency renders black). `tiny-skia` kept as fallback.
  The `wayland` feature is required.
- Don't use iced `opaque()` in the popup: it reports `Interaction::Idle`, which
  `iced_layershell` maps to the Wait (busy) cursor. Block clicks with `mouse_area().on_press()`.

## Popup design

Chosen from mockups at https://claude.ai/artifact/FBRKCpfaYrQKj89iBH9gCZ (rows G1, I1, P5):
- Palette "D": amber `#f4b740` = power, slate `#3a3f4b` = outage, card `#1c1f25`.
- Header: bulb icon + "Lights on/off" + detail ("dark 17:00 – 20:00, in 4 h 50 min");
  group picker at top right as plain text: white "Group" label over muted "1.2 ⌄"; clicking it
  opens a grid of group buttons inside the card (one column per queue, .1/.2 stacked).
  iced `pick_list` was dropped: one padding value for both field and menu items.
- Timeline "G1": 24 hourly pill ticks, past hours dimmed, half-hours split inside a tick,
  "12:10 ▾" pointer over the current hour (ringed), a bracket under each outage with its
  start/end times. Both times of an outage share one row; when outages' labels would overlap
  (e.g. 13:00–13:30 and 15:00–17:00), the past one moves down a row (upcoming ones are placed
  first). Scale labels 00/06/12/18/24 are hidden where they collide. The timeline
  has a fixed width (`timeline::WIDTH`) so its height can account for those rows.
  Hovering a tick rings it and shows just its hour ("14:00") in the
  pointer row (tomorrow's timeline has that row too).
- Don't use `Frame::with_clip` in canvas: on wgpu the clip region is in window coordinates,
  so it clips everything away. Split ticks are drawn as exact pill slices instead.
- Font: system sans (Inter not bundled, to stay simple).
- Tray icon: amber dot = on, amber ring = off, grey = unknown.

## Language

- Setting `language = "en" | "uk"` (default en), switched in Settings; applies to popup, settings,
  tray tooltip/menu and notifications. CLI output and error messages stay English.
- Texts live in `src/i18n/{en,uk}.rs` as one `Texts` struct per language; templates use `{}`
  filled in order by `i18n::fill`. Durations use "год"/"хв" abbreviations, which avoids
  Ukrainian plural forms.

## Install

- Repo: https://github.com/kotakitamaru/loepoweron (public, MIT).
- `curl -fsSL https://github.com/kotakitamaru/loepoweron/releases/latest/download/install.sh | sh`
  downloads `loepoweron-linux-x86_64.tar.gz` (binary, icon, LICENSE) from the latest release and
  installs to `~/.local/bin`, `~/.local/share/{icons,applications}`; `--autostart`, `--uninstall`.
  `LOEPOWERON_URL` overrides the download (used to test with a local tarball and a fake HOME).
- Release: bump version, tag `vX.Y.Z`, push the tag → `.github/workflows/release.yml` builds in
  an `ubuntu:22.04` container (glibc 2.35; a Fedora build needs glibc 2.44) and creates the
  release with the tarball and install.sh. The workflow fails if the tag ≠ Cargo.toml version.
- The binary links only glibc; Wayland, xkbcommon and GPU libraries are loaded at runtime.
- Only one tray runs (lock file in the runtime dir); starting it again opens the popup.
- The tray checks every second whether config.toml changed, so group/language changes from the
  popup show up in the tooltip right away.
- Developer install from source: `cargo install --path . --locked`.

## Windows (not planned)

Data, parsing, config and notification texts are portable. Linux-only parts: tray (ksni, D-Bus),
popup (iced_layershell, Wayland), notifications (zbus). A port would swap those three for a
Windows tray (e.g. tray-icon crate), a normal borderless iced window near the tray, and toast
notifications, behind `#[cfg(target_os)]`.

## Accent colour

- Setting `accent = "#rrggbb"` (absent = amber `#f4b740`), read through `ui::accent(&config)` and
  passed explicitly to everything that used amber: tray icon, bulb, timeline "power on" ticks,
  toggles, selected cells, focused inputs, notification pictures.
- Settings → Accent colour: a swatch circle opens an in-card picker (`ui/picker.rs`, a canvas:
  saturation/brightness square + hue bar, drawn with linear gradients). The colour applies live
  while dragging and is saved on mouse release; "Default" clears it.
- Text on accent-coloured buttons switches dark/light by luminance (`ui::on_accent`).

## Popup placement

- Tray icon click: ksni `activate(x, y)` gives the position; the card is centred on it.
- The tray remembers that position and saves it to `~/.cache/loepoweron/icon-position`, so
  popups opened from the menu (Open, Settings…), from notifications, or by launching the app
  again use it, also after a restart.
- Before the icon has ever been clicked, menu-opened popups go to the top-right corner.
- Right-click gives no position: the panel draws the dbusmenu itself and only sends
  `AboutToShow`; `ContextMenu(x, y)` is sent only to apps drawing their own menu (ksni doesn't).
  Waiting for a pointer event in the overlay was tried; KDE usually only reports it after the
  mouse moves, so it was dropped.

## Group by address

- Settings → Group → "Find my group by address": city, street, building, each a text field
  with up to 6 suggestions (prefix matches first; Enter takes the first). A building with
  several groups asks which is yours. Data: see `notes/api.md` (address → group).
- Saved as `[address]` in config.toml (ids, names, group, `checked` date).
- Followed vs picked by hand: no flag. The group follows the address while `group ==
  address.group`; picking another group by hand overrides it but keeps the address. The
  address's group is outlined in both group grids; clicking it follows the address again.
- The tray re-checks once a day (retries hourly on failure). If LOE moved the building to
  another group: the group follows (unless picked by hand), a notification is sent (always,
  regardless of the schedule-change setting), and `group_notice` shows a banner in the popup
  until closed. If the user still has the old group in the building, it is kept.
- Out of the schedule: a building can have no group ("Не входить", "Інший ОСР", or gone from
  the list); the user's own address once had none for a while, meaning no hourly outages.
  `address.group` is then `None`: notified once ("Your address has no outage group now"),
  banner, Settings says "Not in the hourly schedule now". The shown group stays as it was
  (LOE data may glitch). When the building gets a group again, that is a normal change and the
  group follows it. Such buildings can also be picked in the search.
