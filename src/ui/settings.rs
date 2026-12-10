use iced::widget::{column, row, text, text_input, toggler};
use iced::{Background, Border, Color, Element, Length, alignment};

use chrono::Local;

use super::groups;
use super::{AMBER, BORDER, CARD, FAINT, MUTED, SLATE, TEXT, color, semibold};
use crate::config::{ChangeScope, Config};
use crate::i18n::{Lang, Texts, fill};
use crate::notify::{self, Notifier};

const GROUPS: [&str; 12] = [
    "1.1", "1.2", "2.1", "2.2", "3.1", "3.2", "4.1", "4.2", "5.1", "5.2", "6.1", "6.2",
];
const REMIND_RANGE: (u32, u32) = (1, 240);
const REFRESH_RANGE: (u32, u32) = (1, 60);

/// Text typed into the number fields, kept even while it is not a valid number.
pub struct Form {
    remind: String,
    refresh: String,
    test_result: Option<String>,
}

impl Form {
    pub fn new(config: &Config) -> Self {
        Self {
            remind: config.remind_minutes.to_string(),
            refresh: config.refresh_minutes.to_string(),
            test_result: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Msg {
    Group(String),
    RemindOff(bool),
    RemindOn(bool),
    RemindMinutes(String),
    Changes(ChangeScope),
    Language(Lang),
    RefreshMinutes(String),
    SendTest,
}

/// Applies the change to `config`; returns whether it should be saved.
pub fn update(config: &mut Config, form: &mut Form, msg: Msg) -> bool {
    match msg {
        Msg::Group(g) => config.group = Some(g),
        Msg::RemindOff(on) => config.remind_before_off = on,
        Msg::RemindOn(on) => config.remind_before_on = on,
        Msg::Changes(scope) => config.notify_changes = scope,
        Msg::Language(lang) => config.language = lang,
        Msg::RemindMinutes(s) => {
            let value = minutes(&s, REMIND_RANGE);
            form.remind = s;
            let Some(v) = value else { return false };
            config.remind_minutes = v;
        }
        Msg::SendTest => {
            let group = config.group.as_deref().unwrap_or("1.2");
            form.test_result = Some(send_samples(group, config.language.texts()));
            return false;
        }
        Msg::RefreshMinutes(s) => {
            let value = minutes(&s, REFRESH_RANGE);
            form.refresh = s;
            let Some(v) = value else { return false };
            config.refresh_minutes = v;
        }
    }
    true
}

fn send_samples(group: &str, t: &'static Texts) -> String {
    let now = Local::now().naive_local();
    let sent = Notifier::new().and_then(|n| {
        notify::samples(group, now, t)
            .iter()
            .try_for_each(|sample| n.send(sample))
    });
    match sent {
        Ok(()) => t.sent.to_owned(),
        Err(e) => fill(t.failed, &[&e.to_string()]),
    }
}

fn minutes(s: &str, (min, max): (u32, u32)) -> Option<u32> {
    s.parse().ok().filter(|m| (min..=max).contains(m))
}

pub fn view<'a>(config: &'a Config, form: &'a Form) -> Element<'a, Msg> {
    let reminders_on = config.remind_before_off || config.remind_before_on;
    let t = config.language.texts();
    let languages = Lang::ALL.map(|lang| {
        groups::cell(
            lang.texts().language_name,
            config.language == lang,
            Msg::Language(lang),
        )
    });
    let scopes = [
        (t.my_group, ChangeScope::MyGroup),
        (t.all_groups, ChangeScope::All),
        (t.never, ChangeScope::Off),
    ]
    .map(|(label, scope)| groups::cell(label, config.notify_changes == scope, Msg::Changes(scope)));

    column![
        section(t.language, row(languages).spacing(6).into()),
        section(
            t.group,
            groups::grid(GROUPS, config.group.as_deref(), Msg::Group)
        ),
        section(
            t.notifications,
            column![
                switch(t.before_off, config.remind_before_off, Msg::RemindOff),
                switch(t.before_on, config.remind_before_on, Msg::RemindOn),
                minutes_field(
                    t.remind.0,
                    t.remind.1,
                    &form.remind,
                    REMIND_RANGE,
                    reminders_on,
                    Msg::RemindMinutes
                ),
                column![
                    text(t.on_schedule_change).size(13).color(color(MUTED)),
                    row(scopes).spacing(6),
                ]
                .spacing(6),
                column![
                    groups::cell(t.send_test, false, Msg::SendTest),
                    text(form.test_result.as_deref().unwrap_or_default())
                        .size(12)
                        .color(color(FAINT)),
                ]
                .spacing(6),
            ]
            .spacing(12)
            .into()
        ),
        section(
            t.updates,
            minutes_field(
                t.check_every.0,
                t.check_every.1,
                &form.refresh,
                REFRESH_RANGE,
                true,
                Msg::RefreshMinutes
            )
        ),
    ]
    .spacing(18)
    .into()
}

fn section<'a>(title: &'a str, body: Element<'a, Msg>) -> Element<'a, Msg> {
    column![text(title).size(13).font(semibold()), body]
        .spacing(8)
        .into()
}

fn switch(label: &str, on: bool, msg: fn(bool) -> Msg) -> Element<'_, Msg> {
    row![
        text(label).size(13).color(color(MUTED)).width(Length::Fill),
        toggler(on).on_toggle(msg).size(18).style(|_, status| {
            let on = matches!(
                status,
                toggler::Status::Active { is_toggled: true }
                    | toggler::Status::Hovered { is_toggled: true }
            );
            toggler::Style {
                background: Background::Color(color(if on { AMBER } else { SLATE })),
                background_border_width: 0.0,
                background_border_color: Color::TRANSPARENT,
                foreground: Background::Color(color(if on { CARD } else { MUTED })),
                foreground_border_width: 0.0,
                foreground_border_color: Color::TRANSPARENT,
                text_color: None,
                border_radius: None,
                padding_ratio: 0.1,
            }
        }),
    ]
    .align_y(alignment::Vertical::Center)
    .into()
}

fn minutes_field<'a>(
    before: &'a str,
    after: &'a str,
    value: &'a str,
    range: (u32, u32),
    enabled: bool,
    msg: fn(String) -> Msg,
) -> Element<'a, Msg> {
    let valid = minutes(value, range).is_some();
    let label = color(if enabled { MUTED } else { FAINT });
    let input = text_input("", value)
        .on_input_maybe(enabled.then_some(msg))
        .size(13)
        .width(52)
        .padding([4, 8])
        .align_x(alignment::Horizontal::Center)
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            let border = match (valid, focused) {
                (false, _) => [0xe0, 0x6c, 0x5a],
                (true, true) => AMBER,
                (true, false) => BORDER,
            };
            text_input::Style {
                background: Background::Color(color([0x26, 0x2a, 0x32])),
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
                    ..color(AMBER)
                },
            }
        });
    let hint = if valid {
        String::new()
    } else {
        format!("{}–{}", range.0, range.1)
    };
    row![
        text(before).size(13).color(label),
        input,
        text(after).size(13).color(label),
        text(hint).size(11).color(color(FAINT)),
    ]
    .spacing(8)
    .align_y(alignment::Vertical::Center)
    .into()
}
