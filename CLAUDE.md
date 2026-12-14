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
- Commits: no `Co-Authored-By` (or any Claude attribution) lines in commit messages.
- Never open the popup/tray on the user's screen while testing without asking: the popup
  grabs the keyboard and closes on any click.

## Structure

Group code into folders by feature (one module per concern), not one flat `src/`.
Use `folder/mod.rs` as the module root. Keep `main.rs` to the CLI only.

```
install.sh      installs the latest GitHub release (curl one-liner; --autostart, --uninstall)
.github/        release workflow: tag vX.Y.Z → build on ubuntu:22.04 → GitHub Release
assets/         app icon
src/
  main.rs       CLI (clap) and command dispatch
  config.rs     saved settings (group, language, reminders, …)
  i18n/         UI language: mod.rs (Lang, Texts, fill), en.rs, uk.rs
  loe/          the LOE data source: api.rs (HTTP), schedule.rs (types + parser),
                address.rs (address → group lookup)
  ui/           desktop UI: tray.rs (ksni), popup.rs (iced layer-shell),
                settings.rs, address.rs (address search), groups.rs, timeline.rs (canvas),
                picker.rs (colour picker)
  notify/       desktop notifications: mod.rs (D-Bus), messages.rs (texts), picture.rs (image)
```

New feature → new folder. Every user-facing string goes through `i18n` (add it to `Texts`
and to both en.rs and uk.rs); CLI output and internal errors stay English.
Unit tests go in a separate file: `foo.rs` declares `#[cfg(test)] mod tests;` and the tests live
in `foo/tests.rs` (still a child module, so private items are reachable).

## Notes ("second brain")

Read and update `notes/` when relevant:

- `notes/api.md` — how the LOE site/API works (endpoints, text formats)
- `notes/roadmap.md` — phases, decisions made, open questions
- `notes/notifications-plan.md` — phase 3 plan
