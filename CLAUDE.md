# loepoweron

Desktop tray app showing Lviv (LOE) power outage schedules for a chosen group.
Personal tool, not a product.

## Rules

- Keep it as simple and clean as possible. YAGNI: build only what is needed now.
- Follow Rust best practices: idiomatic code, `cargo fmt`, `cargo clippy` clean, no `unwrap` outside tests.
- Minimal comments: only where the code can't explain itself.
- Prefer few dependencies; don't add a crate for something a few lines can do.
- Add tests for parsing logic.
- Must work on Wayland: KDE Plasma (this PC) and Hyprland + waybar (main PC).
- Never open the popup/tray on the user's screen while testing without asking: the popup
  grabs the keyboard and closes on any click.

## Structure

Group code into folders by feature (one module per concern), not one flat `src/`.
Use `folder/mod.rs` as the module root. Keep `main.rs` to the CLI only.

```
src/
  main.rs       CLI (clap) and command dispatch
  config.rs     saved settings (selected group)
  loe/          the LOE data source: api.rs (HTTP), schedule.rs (types + parser + tests)
  ui/           desktop UI: tray.rs (ksni), popup.rs (iced layer-shell), timeline.rs (canvas)
```

New feature → new folder (e.g. `notify/` for phase 3). Unit tests live next to the code
in `#[cfg(test)] mod tests`.

## Notes ("second brain")

Read and update `notes/` when relevant:

- `notes/api.md` — how the LOE site/API works (endpoints, text formats)
- `notes/roadmap.md` — phases, decisions made, open questions
