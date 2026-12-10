use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time(u32);

impl Time {
    fn parse(h: &str, m: &str) -> Result<Self> {
        let (h, m): (u32, u32) = (h.parse()?, m.parse()?);
        if m >= 60 || h * 60 + m > 24 * 60 {
            bail!("invalid time {h}:{m}");
        }
        Ok(Self(h * 60 + m))
    }

    #[allow(clippy::cast_precision_loss)]
    pub fn hours(self) -> f32 {
        self.0 as f32 / 60.0
    }
}

impl From<NaiveTime> for Time {
    fn from(t: NaiveTime) -> Self {
        Self(t.hour() * 60 + t.minute())
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outage {
    pub from: Time,
    pub to: Time,
}

impl fmt::Display for Outage {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}–{}", self.from, self.to)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub date: NaiveDate,
    pub updated_at: NaiveDateTime,
    pub groups: BTreeMap<String, Vec<Outage>>,
}

static PARAGRAPH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<p>(.*?)</p>").unwrap());
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<[^>]+>").unwrap());
static DATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Графік погодинних відключень на (\d{2}\.\d{2}\.\d{4})").unwrap()
});
static UPDATED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^Інформація станом на (\d{2}:\d{2} \d{2}\.\d{2}\.\d{4})").unwrap()
});
static GROUP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Група (\d\.\d)\.\s*(.*)$").unwrap());
static INTERVAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"з (\d{2}):(\d{2}) до (\d{2}):(\d{2})").unwrap());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Period {
    pub from: NaiveDateTime,
    pub to: NaiveDateTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    On { next_outage: Option<Period> },
    Off { until: NaiveDateTime },
}

impl Schedule {
    fn periods(&self, group: &str) -> impl Iterator<Item = Period> + '_ {
        let midnight = self.date.and_time(NaiveTime::MIN);
        let at = move |t: Time| midnight + TimeDelta::minutes(i64::from(t.0));
        self.groups
            .get(group)
            .into_iter()
            .flatten()
            .map(move |o| Period {
                from: at(o.from),
                to: at(o.to),
            })
    }
}

/// The group's outages over all schedules, with back-to-back ones (also across midnight) merged.
pub fn outages(schedules: &[Schedule], group: &str) -> Vec<Period> {
    let mut periods: Vec<_> = schedules.iter().flat_map(|s| s.periods(group)).collect();
    periods.sort_by_key(|p| p.from);
    let mut merged: Vec<Period> = Vec::new();
    for p in periods {
        match merged.last_mut() {
            Some(last) if p.from <= last.to => last.to = last.to.max(p.to),
            _ => merged.push(p),
        }
    }
    merged
}

/// `None` when there is no schedule for `now`'s date.
pub fn status(schedules: &[Schedule], group: &str, now: NaiveDateTime) -> Option<Status> {
    if !schedules.iter().any(|s| s.date == now.date()) {
        return None;
    }
    let periods = outages(schedules, group);
    if let Some(p) = periods.iter().find(|p| p.from <= now && now < p.to) {
        return Some(Status::Off { until: p.to });
    }
    Some(Status::On {
        next_outage: periods.into_iter().find(|p| p.from > now),
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reminder {
    Off(Period),
    On(Period),
}

impl Reminder {
    pub fn at(self) -> NaiveDateTime {
        match self {
            Self::Off(p) => p.from,
            Self::On(p) => p.to,
        }
    }
}

/// Power changes within `lead` from `now`.
pub fn reminders(
    schedules: &[Schedule],
    group: &str,
    now: NaiveDateTime,
    lead: TimeDelta,
) -> Vec<Reminder> {
    outages(schedules, group)
        .into_iter()
        .flat_map(|p| [Reminder::Off(p), Reminder::On(p)])
        .filter(|r| now < r.at() && r.at() - lead <= now)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change<'a> {
    pub date: NaiveDate,
    pub group: &'a str,
    /// `None` when the day's schedule was not published before.
    pub before: Option<&'a [Outage]>,
    pub after: &'a [Outage],
}

/// Groups whose outages differ between two fetches; a republish with the same times is no change.
pub fn changes<'a>(old: &'a [Schedule], new: &'a [Schedule]) -> Vec<Change<'a>> {
    new.iter()
        .flat_map(|s| {
            let before = old.iter().find(|o| o.date == s.date);
            s.groups.iter().filter_map(move |(group, after)| {
                let before = before.map(|b| b.groups.get(group).map_or(&[][..], Vec::as_slice));
                (before != Some(after.as_slice())).then_some(Change {
                    date: s.date,
                    group,
                    before,
                    after,
                })
            })
        })
        .collect()
}

pub fn total_minutes(outages: &[Outage]) -> i64 {
    outages
        .iter()
        .map(|o| i64::from(o.to.0) - i64::from(o.from.0))
        .sum()
}

pub fn describe(outages: &[Outage]) -> String {
    if outages.is_empty() {
        return "power on all day".to_owned();
    }
    outages
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn is_valid_group(group: &str) -> bool {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d\.\d$").unwrap());
    RE.is_match(group)
}

/// Returns `None` when the schedule is not published yet (empty html).
pub fn parse(html: &str) -> Result<Option<Schedule>> {
    if html.trim().is_empty() {
        return Ok(None);
    }

    let mut date = None;
    let mut updated_at = None;
    let mut groups = BTreeMap::new();

    for p in PARAGRAPH.captures_iter(html) {
        let line = TAG.replace_all(&p[1], "");
        let line = line.trim();

        if let Some(c) = DATE.captures(line) {
            date = Some(NaiveDate::parse_from_str(&c[1], "%d.%m.%Y")?);
        } else if let Some(c) = UPDATED.captures(line) {
            updated_at = Some(NaiveDateTime::parse_from_str(&c[1], "%H:%M %d.%m.%Y")?);
        } else if let Some(c) = GROUP.captures(line) {
            let outages = INTERVAL
                .captures_iter(&c[2])
                .map(|i| {
                    Ok(Outage {
                        from: Time::parse(&i[1], &i[2])?,
                        to: Time::parse(&i[3], &i[4])?,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            if outages.is_empty() && !c[2].starts_with("Електроенергія є") {
                bail!("unrecognized group line: {line}");
            }
            groups.insert(c[1].to_owned(), outages);
        }
    }

    Ok(Some(Schedule {
        date: date.context("schedule date not found")?,
        updated_at: updated_at.context("update time not found")?,
        groups,
    }))
}

#[cfg(test)]
mod tests;
