use anyhow::Result;
use chrono::{Local, NaiveDate, NaiveDateTime, TimeDelta};
use iced::font::Weight;
use iced::widget::{button, canvas, column, container, mouse_area, responsive, row, text};
use iced::{
    Border, Color, Element, Event, Font, Length, Padding, Point, Shadow, Size, Subscription, Task,
    Vector, alignment, event, keyboard,
};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity};
use iced_layershell::settings::{LayerShellSettings, Settings};
use iced_layershell::to_layer_message;

use super::bulb::{self, Bulb};
use super::groups;
use super::settings::{self, Form};
use super::timeline::{self, Timeline};
use super::{BORDER, CARD, FAINT, MUTED, TEXT, color, describe, semibold};
use crate::config::{Config, GroupNotice};
use crate::i18n::{Texts, fill};
use crate::loe::api::Api;
use crate::loe::schedule::{self, Schedule, Status};
use crate::notify;

const CARD_WIDTH: f32 = 340.0;
const EDGE_MARGIN: f32 = 8.0;

enum State {
    Loading,
    Loaded(Vec<Schedule>),
    Failed(String),
}

struct Popup {
    click: Option<Point>,
    config: Config,
    state: State,
    picking: bool,
    /// `Some` while showing settings instead of the schedule.
    settings: Option<Form>,
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Loaded(Result<Vec<Schedule>, String>),
    TogglePicker,
    GroupSelected(String),
    Settings(settings::Msg),
    DismissNotice,
    CardPressed,
    Close,
}

fn update(popup: &mut Popup, message: Message) -> Task<Message> {
    match message {
        Message::Loaded(Ok(s)) => popup.state = State::Loaded(s),
        Message::Loaded(Err(e)) => popup.state = State::Failed(e),
        Message::TogglePicker => popup.picking = !popup.picking,
        Message::GroupSelected(g) => {
            popup.picking = false;
            popup.config.group = Some(g);
            save(popup);
        }
        Message::DismissNotice => {
            popup.config.group_notice = None;
            save(popup);
        }
        Message::Settings(msg) => {
            if let Some(form) = &mut popup.settings {
                let (changed, task) = settings::update(&mut popup.config, form, msg);
                if changed {
                    save(popup);
                }
                return task.map(Message::Settings);
            }
        }
        Message::Close => return iced::exit(),
        _ => {}
    }
    Task::none()
}

fn save(popup: &mut Popup) {
    if let Err(e) = popup.config.save() {
        let t = popup.config.language.texts();
        popup.state = State::Failed(fill(t.cannot_save, &[&format!("{e:#}")]));
        popup.settings = None;
    }
}

fn view(popup: &Popup) -> Element<'_, Message> {
    mouse_area(responsive(move |size| {
        position(card(popup), popup.click, size)
    }))
    .on_press(Message::Close)
    .into()
}

fn position(card: Element<'_, Message>, click: Option<Point>, area: Size) -> Element<'_, Message> {
    let max_left = (area.width - CARD_WIDTH - EDGE_MARGIN).max(EDGE_MARGIN);
    let (left, at_top) = match click {
        Some(p) => (
            (p.x - CARD_WIDTH / 2.0).clamp(EDGE_MARGIN, max_left),
            p.y < area.height / 2.0,
        ),
        None => (max_left, true),
    };
    container(mouse_area(card).on_press(Message::CardPressed))
        .padding(Padding::new(EDGE_MARGIN).left(left))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(if at_top {
            alignment::Vertical::Top
        } else {
            alignment::Vertical::Bottom
        })
        .into()
}

fn card(popup: &Popup) -> Element<'_, Message> {
    let now = Local::now().naive_local();
    let content: Element<_> = match (&popup.settings, &popup.state) {
        (Some(form), _) => column![
            text(popup.config.language.texts().settings)
                .size(15)
                .font(semibold()),
            settings::view(&popup.config, form).map(Message::Settings),
        ]
        .spacing(16)
        .into(),
        (None, state) => schedule_view(popup, state, now),
    };
    container(content)
        .padding(Padding::new(20.0).top(18.0))
        .width(CARD_WIDTH)
        .style(|_| container::Style {
            background: Some(color(CARD).into()),
            border: Border {
                color: color(BORDER),
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: Vector::new(0.0, 8.0),
                blur_radius: 24.0,
            },
            text_color: Some(color(TEXT)),
            ..Default::default()
        })
        .into()
}

fn schedule_view<'a>(
    popup: &'a Popup,
    state: &'a State,
    now: NaiveDateTime,
) -> Element<'a, Message> {
    let t = popup.config.language.texts();
    let accent = super::accent(&popup.config);
    match state {
        State::Loading => text(t.loading).color(color(MUTED)).into(),
        State::Failed(e) => text(e.as_str()).color(color(MUTED)).into(),
        State::Loaded(schedules) => {
            let group = popup.config.group.as_deref();
            let open = popup.picking || group.is_none();
            let mut col = column![].spacing(20);
            if let Some(notice) = &popup.config.group_notice {
                col = col.push(banner(t, notice, group, accent));
            }
            col = col.push(header(t, schedules, group, open, now, accent));
            if open {
                let all = schedules
                    .first()
                    .into_iter()
                    .flat_map(|s| s.groups.keys().map(String::as_str));
                let address = popup.config.address.as_ref();
                let home = address.and_then(|a| a.group.as_deref());
                let mut picker = column![groups::grid(
                    all,
                    group,
                    home,
                    Message::GroupSelected,
                    accent,
                )]
                .spacing(8);
                if let Some(a) = address {
                    let hint = match &a.group {
                        Some(g) => fill(t.outlined_group, &[g, &a.label()]),
                        None => format!("{} · {}", a.label(), t.out_of_schedule),
                    };
                    picker = picker.push(text(hint).size(12).color(color(FAINT)));
                }
                col = col.push(picker);
            }
            if let Some(group) = group {
                let today = now.date();
                col = col
                    .push(day(t, t.today, today, schedules, group, Some(now), accent))
                    .push(day(
                        t,
                        t.tomorrow,
                        today + TimeDelta::days(1),
                        schedules,
                        group,
                        None,
                        accent,
                    ));
            }
            col.into()
        }
    }
}

/// The group change the daily address check found, until closed.
fn banner<'a>(
    t: &Texts,
    notice: &GroupNotice,
    showing: Option<&str>,
    accent: [u8; 3],
) -> Element<'a, Message> {
    let (title, detail) = notify::notice_text(notice, &notice.address, showing, t);
    let close = button(text("×").size(16).color(color(MUTED)))
        .padding([0, 4])
        .on_press(Message::DismissNotice)
        .style(|_, _| button::Style::default());
    container(
        row![
            column![
                text(title).size(13).font(semibold()),
                text(detail).size(12).color(color(MUTED)),
            ]
            .spacing(2)
            .width(Length::Fill),
            close,
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center),
    )
    .padding([8, 10])
    .style(move |_| container::Style {
        background: Some(
            Color {
                a: 0.12,
                ..color(accent)
            }
            .into(),
        ),
        border: Border {
            color: color(accent),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    })
    .into()
}

fn header<'a>(
    t: &'static Texts,
    schedules: &'a [Schedule],
    group: Option<&'a str>,
    picking: bool,
    now: NaiveDateTime,
    accent: [u8; 3],
) -> Element<'a, Message> {
    let status = group.and_then(|g| schedule::status(schedules, g, now));
    let (title, detail) = match group {
        Some(_) => describe(status, now, t),
        None => (t.select_group, String::new()),
    };
    let lit = !matches!(status, Some(Status::Off { .. }));

    let left = row![
        canvas(Bulb { lit, accent })
            .width(bulb::SIZE)
            .height(bulb::SIZE),
        column![
            text(title).size(15).font(semibold()),
            text(detail).size(12).color(color(MUTED)),
        ],
    ]
    .spacing(10)
    .width(Length::Fill)
    .align_y(alignment::Vertical::Center);

    row![
        left,
        column![
            text(t.group).size(13).font(semibold()),
            groups::toggle(group, picking, Message::TogglePicker),
        ]
        .align_x(alignment::Horizontal::Right),
    ]
    .spacing(10)
    .align_y(alignment::Vertical::Center)
    .into()
}

fn day<'a>(
    t: &Texts,
    label: &'a str,
    date: NaiveDate,
    schedules: &'a [Schedule],
    group: &str,
    now: Option<NaiveDateTime>,
    accent: [u8; 3],
) -> Element<'a, Message> {
    let schedule = schedules.iter().find(|s| s.date == date);
    let note = schedule.map_or_else(
        || t.not_published.to_owned(),
        |s| fill(t.updated, &[&s.updated_at.format("%H:%M").to_string()]),
    );
    let timeline = Timeline {
        outages: schedule.map(|s| s.groups.get(group).cloned().unwrap_or_default()),
        now: now.filter(|_| schedule.is_some()).map(|n| n.time().into()),
        accent,
    };
    let height = timeline.height();
    column![
        row![
            text(label).size(12).font(Font {
                weight: Weight::Medium,
                ..Font::DEFAULT
            }),
            container(text(note).size(12).color(color(if schedule.is_some() {
                MUTED
            } else {
                FAINT
            })))
            .width(Length::Fill)
            .align_right(Length::Fill),
        ],
        canvas(timeline).width(timeline::WIDTH).height(height),
    ]
    .spacing(8)
    .into()
}

fn subscription(_: &Popup) -> Subscription<Message> {
    event::listen_with(|event, _, _| match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        }) => Some(Message::Close),
        _ => None,
    })
}

pub fn run(click: Option<Point>, show_settings: bool) -> Result<()> {
    let config = Config::load()?;
    iced_layershell::application(
        move || {
            let popup = Popup {
                click,
                config: config.clone(),
                state: State::Loading,
                picking: false,
                settings: show_settings.then(|| Form::new(&config)),
            };
            let fetch = Task::perform(
                async {
                    Api::new()
                        .and_then(|api| api.fetch())
                        .map_err(|e| format!("{e:#}"))
                },
                Message::Loaded,
            );
            (popup, fetch)
        },
        || env!("CARGO_PKG_NAME").to_owned(),
        update,
        view,
    )
    .style(|_, theme| iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    })
    .subscription(subscription)
    .settings(Settings {
        layer_settings: LayerShellSettings {
            anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
            exclusive_zone: 0,
            keyboard_interactivity: KeyboardInteractivity::Exclusive,
            ..Default::default()
        },
        ..Default::default()
    })
    .run()?;
    Ok(())
}
