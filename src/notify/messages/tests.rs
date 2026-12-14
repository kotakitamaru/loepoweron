use super::*;
use crate::i18n::Lang;
use crate::loe::schedule::{Period, Schedule, parse};
use crate::notify::picture::Picture;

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

fn en() -> &'static Texts {
    Lang::En.texts()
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
    let off = reminder(Reminder::Off(p), "1.2", at("10.12.2026 16:45"), en());
    assert_eq!(off.summary, "Power off in 15 min");
    assert_eq!(
        off.body,
        "<b>17:00 – 24:00</b> · 7 h without power\nGroup 1.2"
    );
    assert_eq!(off.picture, Some(Picture::PowerOff));
    let on = reminder(Reminder::On(p), "1.2", at("10.12.2026 23:50"), en());
    assert_eq!(on.summary, "Power back in 10 min");
    assert_eq!(on.body, "<b>at 24:00</b>\nGroup 1.2");
    assert_eq!(on.picture, Some(Picture::PowerOn));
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
    let mine = "<i>was 17:00–20:00</i>\n\
                now <b>16:00–20:00</b> · 1 h more without power\n\
                Group 1.2";
    assert_eq!(
        changes(&c, ChangeScope::MyGroup, Some("1.2"), today(), en()),
        [Notification {
            texts: en(),
            summary: "Schedule changed · today".to_owned(),
            body: mine.to_owned(),
            picture: Some(Picture::Day(new[0].groups["1.2"].clone())),
        }]
    );
    assert_eq!(
        changes(&c, ChangeScope::All, Some("1.2"), today(), en())[0].body,
        format!("{mine}\nChanged: groups 1.2, 2.1")
    );
    let others = changes(&c, ChangeScope::All, Some("3.1"), today(), en());
    assert_eq!(others[0].body, "Changed: groups 1.2, 2.1");
    assert_eq!(others[0].picture, None);
    assert_eq!(
        changes(&c, ChangeScope::MyGroup, Some("3.1"), today(), en()),
        []
    );
    assert_eq!(
        changes(&c, ChangeScope::Off, Some("1.2"), today(), en()),
        []
    );
}

#[test]
fn tomorrow_published() {
    let new = [day("11.12.2026", &["1.2. Електроенергія є."])];
    let c = schedule::changes(&[], &new);
    assert_eq!(
        changes(&c, ChangeScope::MyGroup, Some("1.2"), today(), en()),
        [Notification {
            texts: en(),
            summary: "Schedule for tomorrow is out".to_owned(),
            body: "<b>power on all day</b>\nGroup 1.2".to_owned(),
            picture: Some(Picture::Day(Vec::new())),
        }]
    );
}

#[test]
fn ukrainian_text() {
    let uk = Lang::Uk.texts();
    let old = [day(
        "10.12.2026",
        &["1.2. Електроенергії немає з 17:00 до 20:00."],
    )];
    let new = [day(
        "10.12.2026",
        &["1.2. Електроенергії немає з 17:00 до 19:30."],
    )];
    let n = &changes(
        &schedule::changes(&old, &new),
        ChangeScope::MyGroup,
        Some("1.2"),
        today(),
        uk,
    )[0];
    assert_eq!(n.summary, "Графік змінено · сьогодні");
    assert_eq!(
        n.body,
        "<i>було 17:00–20:00</i>\n\
         тепер <b>17:00–19:30</b> · на 30 хв менше без світла\n\
         Група 1.2"
    );

    let p = Period {
        from: at("10.12.2026 17:00"),
        to: at("10.12.2026 20:30"),
    };
    let off = reminder(Reminder::Off(p), "1.2", at("10.12.2026 16:45"), uk);
    assert_eq!(off.summary, "Відключення через 15 хв");
    assert_eq!(
        off.body,
        "<b>17:00 – 20:30</b> · 3 год 30 хв без світла\nГрупа 1.2"
    );
}

fn notice(from: Option<&str>, to: Option<&str>) -> GroupNotice {
    GroupNotice {
        address: "Шевченка Т., 406, Львів".to_owned(),
        from: from.map(str::to_owned),
        to: to.map(str::to_owned),
    }
}

#[test]
fn group_change_text() {
    let moved = notice(Some("1.1"), Some("2.1"));
    let followed = group_changed(&moved, Some("2.1"), en());
    assert_eq!(followed.summary, "Your group changed: 1.1 → 2.1");
    assert_eq!(
        followed.body,
        "LOE moved <b>Шевченка Т., 406, Львів</b> from group 1.1 to 2.1"
    );
    let manual = group_changed(&moved, Some("3.2"), en());
    assert!(manual.body.ends_with("\nStill showing group 3.2"));
}

#[test]
fn leaving_and_rejoining_the_schedule() {
    let (summary, text) = notice_text(&notice(Some("1.1"), None), "home", Some("1.1"), en());
    assert_eq!(summary, "Your address has no outage group now");
    assert_eq!(
        text,
        "home isn't in LOE's hourly schedule now (was group 1.1)\nStill showing group 1.1"
    );
    let (summary, text) = notice_text(&notice(None, Some("4.2")), "home", Some("4.2"), en());
    assert_eq!(summary, "Your address is in group 4.2 now");
    assert_eq!(text, "LOE put home back in the hourly schedule");
}
