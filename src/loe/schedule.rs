use std::collections::BTreeMap;
use std::fmt;
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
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

    pub fn from_hours(h: u32) -> Self {
        Self(h * 60)
    }

    #[allow(clippy::cast_precision_loss)]
    pub fn day_fraction(self) -> f32 {
        self.0 as f32 / (24.0 * 60.0)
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

impl Schedule {
    pub fn is_off(&self, group: &str, at: NaiveTime) -> bool {
        let t = Time::from(at);
        self.groups
            .get(group)
            .is_some_and(|o| o.iter().any(|o| o.from <= t && t < o.to))
    }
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
mod tests {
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

    #[test]
    fn detects_outage() {
        let s = parse(HTML).unwrap().unwrap();
        let at = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        assert!(s.is_off("1.1", at(10, 0)));
        assert!(s.is_off("1.2", at(23, 59)));
        assert!(!s.is_off("1.1", at(13, 0)));
        assert!(!s.is_off("2.1", at(12, 0)));
        assert!(!s.is_off("9.9", at(12, 0)));
    }

    #[test]
    fn formats_time() {
        assert_eq!(Time(1440).to_string(), "24:00");
        assert_eq!(Time(65).to_string(), "01:05");
    }
}
