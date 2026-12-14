use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use super::picture::Picture;
use crate::config::{ChangeScope, GroupNotice};
use crate::i18n::{Texts, fill};
use crate::loe::schedule::{self, Change, Outage, Period, Reminder};
use crate::ui::{clock, duration, range};

/// `body` may use the basic markup notification servers support: `<b>`, `<i>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    /// The language it is written in; also gives the app name and action label.
    pub texts: &'static Texts,
    pub summary: String,
    pub body: String,
    pub picture: Option<Picture>,
}

pub fn reminder(r: Reminder, group: &str, now: NaiveDateTime, t: &'static Texts) -> Notification {
    let left = duration(
        TimeDelta::minutes((r.at() - now + TimeDelta::seconds(59)).num_minutes()),
        t,
    );
    let (summary, body, picture) = match r {
        Reminder::Off(p) => (
            fill(t.power_off_in, &[&left]),
            format!(
                "<b>{}</b> · {}",
                range(p),
                fill(t.without_power, &[&duration(p.to - p.from, t)])
            ),
            Picture::PowerOff,
        ),
        Reminder::On(p) => (
            fill(t.power_on_in, &[&left]),
            format!("<b>{}</b>", fill(t.at, &[&clock(p.to, p.from)])),
            Picture::PowerOn,
        ),
    };
    Notification {
        texts: t,
        summary,
        body: format!("{body}\n{}", fill(t.group_n, &[group])),
        picture: Some(picture),
    }
}

/// The daily address check found the building in another group, or in none.
pub fn group_changed(
    notice: &GroupNotice,
    showing: Option<&str>,
    t: &'static Texts,
) -> Notification {
    let address = format!("<b>{}</b>", notice.address);
    let (summary, body) = notice_text(notice, &address, showing, t);
    Notification {
        texts: t,
        summary,
        body,
        picture: None,
    }
}

/// Title and text for a group change, as notified and shown in the popup; `address` is the
/// address as it should appear in the text.
pub fn notice_text(
    notice: &GroupNotice,
    address: &str,
    showing: Option<&str>,
    t: &Texts,
) -> (String, String) {
    let (summary, mut text) = match (notice.from.as_deref(), notice.to.as_deref()) {
        (Some(from), Some(to)) => (
            fill(t.group_changed, &[from, to]),
            fill(t.group_changed_for, &[address, from, to]),
        ),
        (Some(from), None) => (
            t.no_group_now.to_owned(),
            fill(t.left_schedule, &[address, from]),
        ),
        (None, to) => {
            let to = to.unwrap_or("—");
            (
                fill(t.in_group_now, &[to]),
                fill(t.back_in_schedule, &[address]),
            )
        }
    };
    if let Some(group) = showing.filter(|g| Some(*g) != notice.to.as_deref()) {
        text = format!("{text}\n{}", fill(t.still_showing, &[group]));
    }
    (summary, text)
}

/// One notification per changed day.
pub fn changes(
    changes: &[Change],
    scope: ChangeScope,
    group: Option<&str>,
    today: NaiveDate,
    t: &'static Texts,
) -> Vec<Notification> {
    if scope == ChangeScope::Off {
        return Vec::new();
    }
    let mut dates: Vec<_> = changes.iter().map(|c| c.date).collect();
    dates.dedup();
    dates
        .into_iter()
        .filter_map(|date| {
            let day: Vec<_> = changes.iter().filter(|c| c.date == date).collect();
            let mine = day.iter().find(|c| Some(c.group) == group);
            if scope == ChangeScope::MyGroup && mine.is_none() {
                return None;
            }
            let published = day.iter().any(|c| c.before.is_none());

            let mut lines = Vec::new();
            if let Some(c) = mine {
                let group_line = fill(t.group_n, &[c.group]);
                match c.before {
                    None => {
                        lines.push(bold_times(c.after, t));
                        lines.push(format!("{group_line}{}", total(c.after, t)));
                    }
                    Some(before) => {
                        let was = times(before, t);
                        lines.push(format!("<i>{}</i>", fill(t.was, &[&was])));
                        let now = fill(t.now, &[&bold_times(c.after, t)]);
                        lines.push(format!("{now}{}", delta(before, c.after, t)));
                        lines.push(group_line);
                    }
                }
            }
            if scope == ChangeScope::All && !published {
                let groups: Vec<_> = day.iter().map(|c| c.group).collect();
                lines.push(fill(t.changed_groups, &[&groups.join(", ")]));
            }

            let day = day_label(date, today, t);
            let summary = fill(
                if published {
                    t.published
                } else {
                    t.schedule_changed
                },
                &[&day],
            );
            Some(Notification {
                texts: t,
                summary,
                body: lines.join("\n"),
                picture: mine.map(|c| Picture::Day(c.after.to_vec())),
            })
        })
        .collect()
}

/// One of each kind of notification, with made-up times around `now`.
pub fn samples(group: &str, now: NaiveDateTime, t: &'static Texts) -> Vec<Notification> {
    let at = |minutes| now + TimeDelta::minutes(minutes);
    let outage = Period {
        from: at(15),
        to: at(195),
    };
    let today = now.date();
    let tomorrow = today + TimeDelta::days(1);
    let time = |minutes: i64| at(minutes).time().into();
    let before = [Outage {
        from: time(15),
        to: time(195),
    }];
    let after = [Outage {
        from: time(-45),
        to: time(195),
    }];
    let tomorrows = [Outage {
        from: time(120),
        to: time(240),
    }];
    let change = |date, before, after| Change {
        date,
        group,
        before,
        after,
    };
    let mut all = vec![
        reminder(Reminder::Off(outage), group, now, t),
        reminder(Reminder::On(outage), group, at(180), t),
    ];
    all.extend(changes(
        &[
            change(today, Some(&before[..]), &after[..]),
            change(tomorrow, None, &tomorrows[..]),
        ],
        ChangeScope::MyGroup,
        Some(group),
        today,
        t,
    ));
    all
}

fn times(outages: &[Outage], t: &Texts) -> String {
    if outages.is_empty() {
        return t.all_day.to_owned();
    }
    schedule::describe(outages)
}

fn bold_times(outages: &[Outage], t: &Texts) -> String {
    if outages.is_empty() {
        return format!("<b>{}</b>", t.all_day);
    }
    outages
        .iter()
        .map(|o| format!("<b>{o}</b>"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn total(outages: &[Outage], t: &Texts) -> String {
    match schedule::total_minutes(outages) {
        0 => String::new(),
        m => format!(
            " · {}",
            fill(t.without_power, &[&duration(TimeDelta::minutes(m), t)])
        ),
    }
}

fn day_label(date: NaiveDate, today: NaiveDate, t: &Texts) -> String {
    match (date - today).num_days() {
        0 => t.on_today.to_owned(),
        1 => t.on_tomorrow.to_owned(),
        _ => date.format("%d.%m").to_string(),
    }
}

fn delta(before: &[Outage], after: &[Outage], t: &Texts) -> String {
    let diff = schedule::total_minutes(after) - schedule::total_minutes(before);
    let template = match diff.signum() {
        1 => t.more_without_power,
        -1 => t.less_without_power,
        _ => return String::new(),
    };
    format!(
        " · {}",
        fill(template, &[&duration(TimeDelta::minutes(diff.abs()), t)])
    )
}

#[cfg(test)]
mod tests;
