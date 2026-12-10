use anyhow::Result;
use chrono::Local;
use iced::widget::{canvas, column, container, mouse_area, pick_list, responsive, row, text};
use iced::{
    Border, Color, Element, Event, Length, Padding, Point, Shadow, Size, Subscription, Task, Theme,
    Vector, alignment, event, keyboard,
};
use iced_layershell::reexport::{Anchor, KeyboardInteractivity};
use iced_layershell::settings::{LayerShellSettings, Settings};
use iced_layershell::to_layer_message;

use super::timeline::{self, Timeline};
use super::{GREEN, RED, color};
use crate::config::Config;
use crate::loe::api::Api;
use crate::loe::schedule::{self, Schedule};

const CARD_WIDTH: f32 = 320.0;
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
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Loaded(Result<Vec<Schedule>, String>),
    GroupSelected(String),
    CardPressed,
    Close,
}

fn update(popup: &mut Popup, message: Message) -> Task<Message> {
    match message {
        Message::Loaded(Ok(s)) => popup.state = State::Loaded(s),
        Message::Loaded(Err(e)) => popup.state = State::Failed(e),
        Message::GroupSelected(g) => {
            popup.config.group = Some(g);
            if let Err(e) = popup.config.save() {
                popup.state = State::Failed(format!("Cannot save group: {e:#}"));
            }
        }
        Message::Close => return iced::exit(),
        _ => {}
    }
    Task::none()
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
    let content: Element<_> = match &popup.state {
        State::Loading => text("Loading…").into(),
        State::Failed(e) => text(e.as_str()).color(color(RED)).into(),
        State::Loaded(schedules) => schedules_view(popup.config.group.as_deref(), schedules),
    };
    container(content)
        .padding(14)
        .width(CARD_WIDTH)
        .style(|theme: &Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.base.color.into()),
                border: Border {
                    color: palette.background.strong.color,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
                    offset: Vector::new(0.0, 2.0),
                    blur_radius: 12.0,
                },
                text_color: Some(palette.background.base.text),
                ..Default::default()
            }
        })
        .into()
}

fn schedules_view<'a>(group: Option<&str>, schedules: &'a [Schedule]) -> Element<'a, Message> {
    let groups: Vec<String> = schedules
        .first()
        .map_or_else(Vec::new, |s| s.groups.keys().cloned().collect());
    let picker = row![
        text("Group"),
        pick_list(groups, group.map(str::to_owned), Message::GroupSelected),
    ]
    .spacing(10)
    .align_y(alignment::Vertical::Center);

    let Some(group) = group else {
        return column![picker, text("Select your group")]
            .spacing(10)
            .into();
    };

    let now = Local::now().naive_local();
    let mut col = column![picker].spacing(10);
    if let Some(today) = schedules.iter().find(|s| s.date == now.date()) {
        let (label, c) = if today.is_off(group, now.time()) {
            ("● Power off now", RED)
        } else {
            ("● Power on now", GREEN)
        };
        col = col.push(text(label).color(color(c)));
    }
    for s in schedules {
        let header = row![
            text(s.date.format("%d.%m.%Y").to_string()),
            text(format!("updated {}", s.updated_at.format("%H:%M %d.%m")))
                .size(12)
                .style(text::secondary),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Bottom);

        let body: Element<_> = match s.groups.get(group) {
            None => text("no data").into(),
            Some(outages) => column![
                canvas(Timeline {
                    outages: outages.clone(),
                    now: (s.date == now.date()).then(|| now.time().into()),
                })
                .width(Length::Fill)
                .height(timeline::HEIGHT),
                text(schedule::describe(outages)).size(13),
            ]
            .spacing(4)
            .into(),
        };
        col = col.push(column![header, body].spacing(6));
    }
    col.into()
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

pub fn run(click: Option<Point>) -> Result<()> {
    let config = Config::load()?;
    iced_layershell::application(
        move || {
            let popup = Popup {
                click,
                config: config.clone(),
                state: State::Loading,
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
