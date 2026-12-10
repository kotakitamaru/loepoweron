# loepoweron

Desktop tray app showing Lviv (LOE) power outage schedules for a chosen group.
Personal tool, not a product.

## Rules

- Keep it as simple and clean as possible. YAGNI: build only what is needed now.
- Follow Rust best practices: idiomatic code, `cargo fmt`, `cargo clippy` clean, no `unwrap` outside tests.
- Minimal comments: only where the code can't explain itself.
- Prefer few dependencies; don't add a crate for something a few lines can do.
- Add tests for parsing logic.

## Notes ("second brain")

Read and update `notes/` when relevant:

- `notes/api.md` — how the LOE site/API works (endpoints, text formats)
- `notes/roadmap.md` — phases, decisions made, open questions
