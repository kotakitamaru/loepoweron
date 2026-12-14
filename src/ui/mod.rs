mod address;
mod bulb;
mod groups;
mod picker;
pub mod popup;
mod settings;
mod timeline;
pub mod tray;

use chrono::{NaiveDateTime, NaiveTime};
use iced::font::Weight;
use iced::widget::{button, text, text_input};
use iced::{Background, Border, Color, Font};

use crate::config::Config;
use crate::i18n::{Texts, fill};
use crate::loe::schedule::{Period, Status};

pub const AMBER: [u8; 3] = [0xf4, 0xb7, 0x40];
pub const SLATE: [u8; 3] = [0x3a, 0x3f, 0x4b];
pub const CARD: [u8; 3] = [0x1c, 0x1f, 0x25];
const BORDER: [u8; 3] = [0x2e, 0x33, 0x3d];
const TEXT: [u8; 3] = [0xe9, 0xe6, 0xdf];
pub const MUTED: [u8; 3] = [0xa8, 0xa4, 0x9a];
pub const FAINT: [u8; 3] = [0x8a, 0x86, 0x7d];
const FIELD: [u8; 3] = [0x26, 0x2a, 0x32];
const INVALID: [u8; 3] = [0xe0, 0x6c, 0x5a];

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgb8(r, g, b)
}

/// The user's accent colour, amber by default.
pub fn accent(config: &Config) -> [u8; 3] {
    config
        .accent
        .as_deref()
        .and_then(picker::parse_hex)
        .unwrap_or(AMBER)
}

/// Text colour that stays readable on top of `accent`.
fn on_accent([r, g, b]: [u8; 3]) -> [u8; 3] {
    let luminance = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
    if luminance > 140.0 { CARD } else { TEXT }
}

/// A small secondary button; greyed out without a message.
fn small_button<M: Clone>(label: &str, on_press: Option<M>) -> button::Button<'_, M> {
    button(text(label).size(12))
        .padding([4, 10])
        .on_press_maybe(on_press)
        .style(|_, status| button::Style {
            background: Some(color(FIELD).into()),
            text_color: color(match status {
                button::Status::Disabled => FAINT,
                button::Status::Hovered => TEXT,
                _ => MUTED,
            }),
            border: Border {
                radius: 6.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        })
}

/// Text field style: accent outline when focused, red when `valid` is false.
fn field_style(
    accent: [u8; 3],
    valid: bool,
    enabled: bool,
) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let focused = matches!(status, text_input::Status::Focused { .. });
        let border = match (valid, focused) {
            (false, _) => INVALID,
            (true, true) => accent,
            (true, false) => BORDER,
        };
        text_input::Style {
            background: Background::Color(color(FIELD)),
            border: Border {
                color: color(border),
                width: 1.0,
                radius: 6.0.into(),
            },
            icon: color(MUTED),
            placeholder: color(FAINT),
            value: color(if enabled { TEXT } else { FAINT }),
            selection: Color {
                a: 0.4,
                ..color(accent)
            },
        }
    }
}

fn semibold() -> Font {
    Font {
        weight: Weight::Semibold,
        ..Font::DEFAULT
    }
}

/// Headline and detail line for the current power status.
fn describe(status: Option<Status>, now: NaiveDateTime, t: &Texts) -> (&'static str, String) {
    match status {
        None => (t.no_schedule, t.no_schedule_detail.to_owned()),
        Some(Status::On { next_outage: None }) => (t.lights_on, t.no_outages.to_owned()),
        Some(Status::On {
            next_outage: Some(p),
        }) => {
            let detail = if p.from.date() == now.date() {
                fill(t.dark_in, &[&range(p), &duration(p.from - now, t)])
            } else {
                fill(t.dark_tomorrow, &[&range(p)])
            };
            (t.lights_on, detail)
        }
        Some(Status::Off { until }) => {
            let detail = if until.date() == now.date() || until.time() == NaiveTime::MIN {
                fill(t.back_in, &[&clock(until, now), &duration(until - now, t)])
            } else {
                fill(t.back_tomorrow, &[&until.format("%H:%M").to_string()])
            };
            (t.lights_off, detail)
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

pub(crate) fn duration(d: chrono::TimeDelta, t: &Texts) -> String {
    let (h, m) = (d.num_hours(), d.num_minutes() % 60);
    let hours = fill(t.hours, &[&h.to_string()]);
    let minutes = fill(t.minutes, &[&m.to_string()]);
    match (h, m) {
        (0, _) => minutes,
        (_, 0) => hours,
        _ => format!("{hours} {minutes}"),
    }
}
