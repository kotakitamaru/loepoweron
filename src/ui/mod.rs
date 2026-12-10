mod bulb;
mod groups;
pub mod popup;
mod settings;
mod timeline;
pub mod tray;

use chrono::{NaiveDateTime, NaiveTime};
use iced::font::Weight;
use iced::{Color, Font};

use crate::loe::schedule::{Period, Status};

pub const AMBER: [u8; 3] = [0xf4, 0xb7, 0x40];
pub const SLATE: [u8; 3] = [0x3a, 0x3f, 0x4b];
pub const CARD: [u8; 3] = [0x1c, 0x1f, 0x25];
const BORDER: [u8; 3] = [0x2e, 0x33, 0x3d];
const TEXT: [u8; 3] = [0xe9, 0xe6, 0xdf];
pub const MUTED: [u8; 3] = [0xa8, 0xa4, 0x9a];
pub const FAINT: [u8; 3] = [0x8a, 0x86, 0x7d];

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgb8(r, g, b)
}

fn semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..Font::DEFAULT
    }
}

/// Headline and detail line for the current power status.
fn describe(status: Option<Status>, now: NaiveDateTime) -> (&'static str, String) {
    match status {
        None => (
            "No schedule",
            "today's schedule is not available".to_owned(),
        ),
        Some(Status::On { next_outage: None }) => ("Lights on", "no outages scheduled".to_owned()),
        Some(Status::On {
            next_outage: Some(p),
        }) => {
            let detail = if p.from.date() == now.date() {
                format!("dark {}, in {}", range(p), duration(p.from - now))
            } else {
                format!("dark tomorrow {}", range(p))
            };
            ("Lights on", detail)
        }
        Some(Status::Off { until }) => {
            let detail = if until.date() == now.date() || until.time() == NaiveTime::MIN {
                format!(
                    "back at {}, in {}",
                    clock(until, now),
                    duration(until - now)
                )
            } else {
                format!("back tomorrow at {}", until.format("%H:%M"))
            };
            ("Lights off", detail)
        }
    }
}

pub(crate) fn range(p: Period) -> String {
    format!("{} – {}", p.from.format("%H:%M"), clock(p.to, p.from))
}

pub(crate) fn clock(t: NaiveDateTime, day: NaiveDateTime) -> String {
    if t.time() == NaiveTime::MIN && t.date() > day.date() {
        "24:00".to_owned()
    } else {
        t.format("%H:%M").to_string()
    }
}

pub(crate) fn duration(d: chrono::TimeDelta) -> String {
    let (h, m) = (d.num_hours(), d.num_minutes() % 60);
    match (h, m) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}
