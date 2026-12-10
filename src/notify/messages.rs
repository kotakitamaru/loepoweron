use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use crate::config::ChangeScope;
use crate::loe::schedule::{self, Change, Outage, Period, Reminder};
use crate::ui::{clock, duration, range};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub summary: String,
    pub body: String,
}

pub fn reminder(r: Reminder, group: &str, now: NaiveDateTime) -> Notification {
    let left = duration(TimeDelta::minutes(
        (r.at() - now + TimeDelta::seconds(59)).num_minutes(),
    ));
    let (summary, body) = match r {
        Reminder::Off(p) => (format!("Power off in {left}"), range(p)),
        Reminder::On(p) => (
            format!("Power back in {left}"),
            format!("at {}", clock(p.to, p.from)),
        ),
    };
    Notification {
        summary,
        body: format!("Group {group} · {body}"),
    }
}

/// One notification per changed day.
pub fn changes(
    changes: &[Change],
    scope: ChangeScope,
    group: Option<&str>,
    today: NaiveDate,
) -> Vec<Notification> {
    let mut dates: Vec<_> = changes.iter().map(|c| c.date).collect();
    dates.dedup();
    dates
        .into_iter()
        .filter_map(|date| {
            let day: Vec<_> = changes.iter().filter(|c| c.date == date).collect();
            let mine = day.iter().find(|c| Some(c.group) == group);
            let published = day.iter().any(|c| c.before.is_none());
            let label = day_label(date, today);

            let summary = if published {
                format!("{label}'s schedule is out")
            } else {
                "Schedule changed".to_owned()
            };
            let mine = mine.map(|c| match c.before {
                None => format!("Group {}: {}", c.group, schedule::describe(c.after)),
                Some(before) => format!(
                    "Group {}: {} → {}{}",
                    c.group,
                    schedule::describe(before),
                    schedule::describe(c.after),
                    delta(before, c.after)
                ),
            });
            let body = match scope {
                ChangeScope::Off => return None,
                ChangeScope::MyGroup => mine?,
                ChangeScope::All if published => mine.unwrap_or_default(),
                ChangeScope::All => {
                    let groups: Vec<_> = day.iter().map(|c| c.group).collect();
                    let all = format!("{label}: groups {}", groups.join(", "));
                    mine.map_or(all.clone(), |m| format!("{all}\n{m}"))
                }
            };
            let body = if scope == ChangeScope::MyGroup && !published {
                format!("{label}. {body}")
            } else {
                body
            };
            Some(Notification { summary, body })
        })
        .collect()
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
            " ({} more without power)",
            duration(TimeDelta::minutes(diff))
        ),
        -1 => format!(
            " ({} less without power)",
            duration(TimeDelta::minutes(-diff))
        ),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests;
