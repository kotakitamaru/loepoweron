use super::*;
use crate::loe::schedule::{Period, Schedule, parse};

fn day(date: &str, lines: &[&str]) -> Schedule {
    let groups = lines.join("</p><p>Група ");
    let html = format!(
        "<p>Графік погодинних відключень на {date}</p>\
         <p>Інформація станом на 00:00 {date}</p><p>Група {groups}</p>"
    );
    parse(&html).unwrap().unwrap()
}

fn at(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%d.%m.%Y %H:%M").unwrap()
}

fn today() -> NaiveDate {
    at("10.12.2026 00:00").date()
}

#[test]
fn reminder_text() {
    let p = Period {
        from: at("10.12.2026 17:00"),
        to: at("11.12.2026 00:00"),
    };
    let off = reminder(Reminder::Off(p), "1.2", at("10.12.2026 16:45"));
    assert_eq!(off.summary, "Power off in 15 min");
    assert_eq!(off.body, "Group 1.2 · 17:00 – 24:00");
    let on = reminder(Reminder::On(p), "1.2", at("10.12.2026 23:50"));
    assert_eq!(on.summary, "Power back in 10 min");
    assert_eq!(on.body, "Group 1.2 · at 24:00");
}

#[test]
fn my_group_change() {
    let old = [day(
        "10.12.2026",
        &[
            "1.2. Електроенергії немає з 17:00 до 20:00.",
            "2.1. Електроенергія є.",
        ],
    )];
    let new = [day(
        "10.12.2026",
        &[
            "1.2. Електроенергії немає з 16:00 до 20:00.",
            "2.1. Електроенергії немає з 08:00 до 09:00.",
        ],
    )];
    let c = schedule::changes(&old, &new);
    assert_eq!(
        changes(&c, ChangeScope::MyGroup, Some("1.2"), today()),
        [Notification {
            summary: "Schedule changed".to_owned(),
            body: "Today. Group 1.2: 17:00–20:00 → 16:00–20:00 (1 h more without power)".to_owned(),
        }]
    );
    assert_eq!(
        changes(&c, ChangeScope::All, Some("1.2"), today())[0].body,
        "Today: groups 1.2, 2.1\nGroup 1.2: 17:00–20:00 → 16:00–20:00 (1 h more without power)"
    );
    assert_eq!(changes(&c, ChangeScope::MyGroup, Some("3.1"), today()), []);
    assert_eq!(changes(&c, ChangeScope::Off, Some("1.2"), today()), []);
}

#[test]
fn tomorrow_published() {
    let new = [day("11.12.2026", &["1.2. Електроенергія є."])];
    let c = schedule::changes(&[], &new);
    assert_eq!(
        changes(&c, ChangeScope::MyGroup, Some("1.2"), today()),
        [Notification {
            summary: "Tomorrow's schedule is out".to_owned(),
            body: "Group 1.2: power on all day".to_owned(),
        }]
    );
}
