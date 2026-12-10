use super::*;

const HTML: &str = "<div><p><b>Графік погодинних відключень на 10.12.2026</b></p>\n\
    <p><b>Інформація станом на 04:25 10.12.2026</b></p>\n\
    <p>Група 1.1. Електроенергії немає з 10:00 до 13:00.</p>\n\
    <p>Група 1.2. Електроенергії немає з 02:30 до 04:30, з 22:00 до 24:00.</p>\n\
    <p>Група 2.1. Електроенергія є.</p>\n</div>";

#[test]
fn parses_schedule() {
    let s = parse(HTML).unwrap().unwrap();
    assert_eq!(s.date, NaiveDate::from_ymd_opt(2026, 12, 10).unwrap());
    assert_eq!(s.updated_at.to_string(), "2026-12-10 04:25:00");
    assert_eq!(s.groups.len(), 3);
    assert_eq!(
        s.groups["1.2"],
        vec![
            Outage {
                from: Time(150),
                to: Time(270)
            },
            Outage {
                from: Time(1320),
                to: Time(1440)
            },
        ]
    );
    assert_eq!(s.groups["2.1"], []);
}

#[test]
fn empty_html_means_unpublished() {
    assert_eq!(parse("").unwrap(), None);
}

#[test]
fn rejects_unknown_group_text() {
    let html = HTML.replace("Електроенергія є", "Щось нове");
    assert!(parse(&html).is_err());
}

fn day(date: &str, line: &str) -> Schedule {
    let html = format!(
        "<p>Графік погодинних відключень на {date}</p>\
         <p>Інформація станом на 00:00 {date}</p><p>Група 1.1. {line}</p>"
    );
    parse(&html).unwrap().unwrap()
}

fn at(s: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(s, "%d.%m.%Y %H:%M").unwrap()
}

#[test]
fn status_on_with_next_outage_today() {
    let s = [day(
        "10.12.2026",
        "Електроенергії немає з 08:00 до 10:00, з 17:00 до 20:00.",
    )];
    assert_eq!(
        status(&s, "1.1", at("10.12.2026 12:10")),
        Some(Status::On {
            next_outage: Some(Period {
                from: at("10.12.2026 17:00"),
                to: at("10.12.2026 20:00"),
            })
        })
    );
}

#[test]
fn status_off_continues_past_midnight() {
    let s = [
        day("10.12.2026", "Електроенергії немає з 22:00 до 24:00."),
        day("11.12.2026", "Електроенергії немає з 00:00 до 02:00."),
    ];
    assert_eq!(
        status(&s, "1.1", at("10.12.2026 23:00")),
        Some(Status::Off {
            until: at("11.12.2026 02:00")
        })
    );
}

#[test]
fn status_next_outage_tomorrow() {
    let s = [
        day("10.12.2026", "Електроенергія є."),
        day("11.12.2026", "Електроенергії немає з 06:00 до 09:00."),
    ];
    let Some(Status::On {
        next_outage: Some(p),
    }) = status(&s, "1.1", at("10.12.2026 12:00"))
    else {
        panic!("expected power on with a next outage");
    };
    assert_eq!(p.from, at("11.12.2026 06:00"));
}

#[test]
fn status_unknown_without_todays_schedule() {
    let s = [day("11.12.2026", "Електроенергія є.")];
    assert_eq!(status(&s, "1.1", at("10.12.2026 12:00")), None);
}

#[test]
fn formats_time() {
    assert_eq!(Time(1440).to_string(), "24:00");
    assert!((Time(90).hours() - 1.5).abs() < f32::EPSILON);
    assert_eq!(Time(65).to_string(), "01:05");
}

#[test]
fn reminds_before_off_and_on() {
    let s = [day("10.12.2026", "Електроенергії немає з 17:00 до 20:00.")];
    let p = Period {
        from: at("10.12.2026 17:00"),
        to: at("10.12.2026 20:00"),
    };
    let lead = TimeDelta::minutes(15);
    assert_eq!(reminders(&s, "1.1", at("10.12.2026 16:44"), lead), []);
    assert_eq!(
        reminders(&s, "1.1", at("10.12.2026 16:45"), lead),
        [Reminder::Off(p)]
    );
    assert_eq!(reminders(&s, "1.1", at("10.12.2026 17:00"), lead), []);
    assert_eq!(
        reminders(&s, "1.1", at("10.12.2026 19:50"), lead),
        [Reminder::On(p)]
    );
}

#[test]
fn no_reminder_between_back_to_back_outages() {
    let s = [
        day("10.12.2026", "Електроенергії немає з 22:00 до 24:00."),
        day("11.12.2026", "Електроенергії немає з 00:00 до 02:00."),
    ];
    assert_eq!(
        reminders(&s, "1.1", at("10.12.2026 23:50"), TimeDelta::minutes(15)),
        []
    );
}

#[test]
fn detects_changed_and_published_days() {
    let old = [day("10.12.2026", "Електроенергії немає з 17:00 до 20:00.")];
    let new = [
        day("10.12.2026", "Електроенергії немає з 16:00 до 20:00."),
        day("11.12.2026", "Електроенергія є."),
    ];
    let c = changes(&old, &new);
    assert_eq!(c.len(), 2);
    assert_eq!(c[0].before, Some(&old[0].groups["1.1"][..]));
    assert_eq!(c[0].after, &new[0].groups["1.1"][..]);
    assert_eq!((c[1].date, c[1].before), (new[1].date, None));
}

#[test]
fn republish_with_same_times_is_no_change() {
    let old = [day("10.12.2026", "Електроенергії немає з 17:00 до 20:00.")];
    let mut new = old.clone();
    new[0].updated_at = at("10.12.2026 13:11");
    assert_eq!(changes(&old, &new), []);
}
