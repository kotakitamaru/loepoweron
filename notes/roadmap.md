# Roadmap

1. CLI: fetch + parse schedule, remember group, poll, store history. ← current
2. Tray icon + small window with schedule, group picker.
3. Notifications before power off/on.

## Decisions

- Blocking `reqwest` (no async runtime) — a polling thread is enough.
- History: append-only JSONL file, a new line only when the schedule changes.
- Config (selected group): TOML in the platform config dir.
- Times as minutes since midnight (`24:00` must be representable).
