use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use super::picture::Picture;
use crate::config::ChangeScope;
use crate::loe::schedule::{self, Change, Outage, Period, Reminder};
use crate::ui::{clock, duration, range};

/// `body` may use the basic markup notification servers support: `<b>`, `<i>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub summary: String,
    pub body: String,
    pub picture: Option<Picture>,
}

pub fn reminder(r: Reminder, group: &str, now: NaiveDateTime) -> Notification {
    let left = duration(TimeDelta::minutes(
        (r.at() - now + TimeDelta::seconds(59)).num_minutes(),
    ));
    let (summary, body, picture) = match r {
        Reminder::Off(p) => (
            format!("Power off in {left}"),
            format!(
                "<b>{}</b> · {} without power",
                range(p),
                duration(p.to - p.from)
            ),
            Picture::PowerOff,
        ),
        Reminder::On(p) => (
            format!("Power back in {left}"),
            format!("<b>at {}</b>", clock(p.to, p.from)),
            Picture::PowerOn,
        ),
    };
    Notification {
        summary,
        body: format!("{body}\nGroup {group}"),
        picture: Some(picture),
    }
}

/// One notification per changed day.
pub fn changes(
    changes: &[Change],
    scope: ChangeScope,
    group: Option<&str>,
    today: NaiveDate,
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
            let label = day_label(date, today);

            let mut lines = Vec::new();
            if let Some(c) = mine {
                match c.before {
                    None => lines.push(format!(
                        "{}\nGroup {}{}",
                        bold_times(c.after),
                        c.group,
                        total(c.after)
                    )),
                    Some(before) => {
                        lines.push(format!("<i>was {}</i>", schedule::describe(before)));
                        lines.push(format!(
                            "now {}{}",
                            bold_times(c.after),
                            delta(before, c.after)
                        ));
                        lines.push(format!("Group {}", c.group));
                    }
                }
            }
            if scope == ChangeScope::All && !published {
                let groups: Vec<_> = day.iter().map(|c| c.group).collect();
                lines.push(format!("Changed: groups {}", groups.join(", ")));
            }

            let summary = if published {
                format!("{label}'s schedule is out")
            } else {
                format!("Schedule changed · {}", label.to_lowercase())
            };
            Some(Notification {
                summary,
                body: lines.join("\n"),
                picture: mine.map(|c| Picture::Day(c.after.to_vec())),
            })
        })
        .collect()
}

fn bold_times(outages: &[Outage]) -> String {
    if outages.is_empty() {
        return "<b>power on all day</b>".to_owned();
    }
    outages
        .iter()
        .map(|o| format!("<b>{o}</b>"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn total(outages: &[Outage]) -> String {
    match schedule::total_minutes(outages) {
        0 => String::new(),
        m => format!(" · {} without power", duration(TimeDelta::minutes(m))),
    }
}

/// One of each kind of notification, with made-up times around `now`.
pub fn samples(group: &str, now: NaiveDateTime) -> Vec<Notification> {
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
        reminder(Reminder::Off(outage), group, now),
        reminder(Reminder::On(outage), group, at(180)),
    ];
    all.extend(changes(
        &[
            change(today, Some(&before[..]), &after[..]),
            change(tomorrow, None, &tomorrows[..]),
        ],
        ChangeScope::MyGroup,
        Some(group),
        today,
    ));
    all
}

fn day_label(date: NaiveDate, today: NaiveDate) -> String {
    match (date - today).num_days() {
        0 => "Today".to_owned(),
        1 => "Tomorrow".to_owned(),
        _ => date.format("%d.%m").to_string(),
    }
}

fn delta(before: &[schedule::Outage], after: &[schedule::Outage]) -> String {
    let diff = schedule::total_minutes(after) - schedule::total_minutes(before);
    match diff.signum() {
        1 => format!(
            " · {} more without power",
            duration(TimeDelta::minutes(diff))
        ),
        -1 => format!(
            " · {} less without power",
            duration(TimeDelta::minutes(-diff))
        ),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
