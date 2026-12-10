# Phase 3: notifications + settings — plan

## Goal

1. **Reminders** for the selected group: N minutes before power goes off and before it comes back.
2. **Schedule changes**: notify when a published schedule changes (more/less outage time,
   tomorrow's schedule published) — for the selected group only, or for any group.
3. **Settings** in the popup: group, reminder lead time, change notifications scope, refresh interval.

## Settings (config.toml)

```toml
group = "1.2"
remind_before_off = true       # reminder before power goes off
remind_before_on = true        # reminder before power comes back
remind_minutes = 15            # lead time for both, typed by the user (1–240)
notify_changes = "my-group"     # "my-group" | "all" | "off"
refresh_minutes = 5            # typed by the user (1–60)
```

- New fields get `#[serde(default)]` so existing config files keep working.
- `refresh_minutes` replaces the `tray --minutes` flag.
- The tray already re-reads config every minute, so changes apply without restart.

## Where it runs

Everything happens in the long-running **tray** process (the popup is short-lived):
- every minute: check due reminders (already ticking every 60 s), honouring the two toggles;
- after each fetch: compare with the previous fetch and notify about changes.

## Logic (pure, unit-tested) — `src/loe/schedule.rs`

- `transitions(schedules, group) -> Vec<Transition { at, kind: Off | On }>` — built from the
  same periods as `status()`, merging back-to-back outages (also across midnight).
- `changes(old, new, scope, group) -> Vec<Change>` per date:
  - `Published { date, outages }` — a day that had no schedule now has one;
  - `Changed { date, group, before, after }` — a group's outages differ
    (wording from total outage time: "+1 h without power" / "−30 min").
  - `updated_at` changing alone (same outages) is not a change.

## Notifications — `src/notify/`

```
src/notify/
  mod.rs        Notifier: send + on_click via D-Bus org.freedesktop.Notifications
                (zbus 5, already pulled in by ksni; notify-rust would add zbus 6)
  messages.rs   notification texts (pure, tested)
```

- Sent reminders are remembered in memory as `(kind, at)`; a moved outage has a new `at`,
  so it is reminded again. A tray restart inside the window may repeat one reminder — fine.
- The first fetch after start is the baseline; changes while the app was closed are not reported.

Look (design N3, chosen on the canvas):
- Title: "Power off in 15 min" / "Power back in 15 min" / "Schedule changed · today" /
  "Tomorrow's schedule is out".
- Body uses `<b>`/`<i>` markup and line breaks, e.g.
  "<i>was 17:00–20:00</i> / now <b>16:00–20:00</b> · 1 h more without power / Group 1.2".
- A 48 px picture (rendered at 96 px) sent as the `image-data` hint, drawn with tiny-skia
  (already in the tree via iced) in `notify/picture.rs`: grey bulb (off), lit amber bulb
  (back), calendar with eight 3-hour ticks (schedule). Plasma reports body-markup and
  body-images; mako/dunst support markup and image-data too.

## Settings UI

- Tray menu: Open · Settings… · Quit.
- "Settings…" runs `popup --settings`: the same card, showing `ui/settings.rs` instead of the
  schedule (top-right, closes on outside click / Esc like the popup).
- Sections: Language · Group (grid) · Notifications (two reminder toggles, "Remind [15] min
  before", "Notify when the schedule changes: My group / All groups / Never", test button) ·
  Updates ("Check every [5] min"). The change option sits under Notifications on purpose: on its
  own it read like a filter on which schedules are fetched.
- Everything saves immediately; a number field saves only while valid (red border + range hint
  otherwise). The tray re-reads config every minute.
- "Send test notifications" button in settings sends one of each kind with made-up times
  (`notify::samples`). It is sent by the popup process, so clicking these doesn't open the
  popup (only the tray listens for clicks on its own notifications).

## Steps

1. Config fields + defaults; tray uses `refresh_minutes`. ✓
2. `reminders()` (from merged `outages()`) + tests. ✓
3. `changes()` + tests. ✓
4. `notify::Notifier` over zbus; reminders + change detection in the tray loop;
   clicking a notification opens the popup (ActionInvoked "default"). ✓
5. Settings page (from the tray menu) with a test-notifications button. ✓
6. Update notes; manual test (with the user's OK, since it pops notifications).

## Notes

- Hyprland needs a notification daemon running (mako, dunst, swaync…); KDE has one built in.
