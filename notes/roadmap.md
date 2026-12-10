# Roadmap

1. CLI: fetch + parse schedule, remember group, poll, show history. ✓
2. Tray icon + small window with schedule, group picker. ✓
3. Notifications before power off/on. ← next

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
