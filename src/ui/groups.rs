use std::collections::BTreeMap;

use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Stroke};
use iced::widget::{button, canvas as canvas_widget, column, row, text};
use iced::{Border, Element, Length, Point, Rectangle, Renderer, Theme, alignment, mouse};

use super::{BORDER, MUTED, TEXT, color, on_accent};

const CELL_BG: [u8; 3] = [0x26, 0x2a, 0x32];

/// The current group with an arrow; toggles the grid.
pub fn toggle<'a, M: Clone + 'a>(
    group: Option<&'a str>,
    open: bool,
    on_press: M,
) -> Element<'a, M> {
    let label = row![
        text(group.unwrap_or("—")).size(13),
        canvas_widget(Chevron { up: open }).width(12).height(12),
    ]
    .spacing(4)
    .align_y(alignment::Vertical::Center);

    button(label)
        .padding(0)
        .on_press(on_press)
        .style(|_, status| button::Style {
            text_color: color(if matches!(status, button::Status::Hovered) {
                TEXT
            } else {
                MUTED
            }),
            ..button::Style::default()
        })
        .into()
}

/// All groups as a grid: one column per queue (1–6), sub-groups stacked.
/// `home`, the address's group, gets an accent outline.
pub fn grid<'a, M: Clone + 'a>(
    groups: impl IntoIterator<Item = &'a str>,
    selected: Option<&str>,
    home: Option<&str>,
    on_select: impl Fn(String) -> M,
    accent: [u8; 3],
) -> Element<'a, M> {
    let mut columns: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for g in groups {
        columns
            .entry(g.split('.').next().unwrap_or(g))
            .or_default()
            .push(g);
    }
    let columns = columns.into_values().map(|gs| {
        column(gs.into_iter().map(|g| {
            marked_cell(
                g,
                selected == Some(g),
                home == Some(g),
                on_select(g.to_owned()),
                accent,
            )
        }))
        .spacing(6)
        .width(Length::Fill)
        .into()
    });
    row(columns).spacing(6).into()
}

/// A button in the grid style; filled with the accent when selected.
pub fn cell<'a, M: Clone + 'a>(
    label: &'a str,
    selected: bool,
    on_press: M,
    accent: [u8; 3],
) -> Element<'a, M> {
    marked_cell(label, selected, false, on_press, accent)
}

fn marked_cell<'a, M: Clone + 'a>(
    label: &'a str,
    selected: bool,
    marked: bool,
    on_press: M,
    accent: [u8; 3],
) -> Element<'a, M> {
    button(
        text(label)
            .size(13)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center),
    )
    .width(Length::Fill)
    .padding([6, 0])
    .on_press(on_press)
    .style(move |_, status| {
        let hovered = matches!(status, button::Status::Hovered);
        let (bg, fg) = match (selected, hovered) {
            (true, _) => (accent, on_accent(accent)),
            (false, true) => (BORDER, TEXT),
            (false, false) => (CELL_BG, TEXT),
        };
        button::Style {
            background: Some(color(bg).into()),
            text_color: color(fg),
            border: Border {
                color: color(accent),
                width: if marked { 1.5 } else { 0.0 },
                radius: 6.0.into(),
            },
            ..button::Style::default()
        }
    })
    .into()
}

struct Chevron {
    up: bool,
}

impl<M> canvas::Program<M> for Chevron {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let (edge, tip) = if self.up { (7.5, 4.5) } else { (4.5, 7.5) };
        let path = Path::new(|p| {
            p.move_to(Point::new(3.0, edge));
            p.line_to(Point::new(6.0, tip));
            p.line_to(Point::new(9.0, edge));
        });
        let stroke = Stroke::default()
            .with_color(color(MUTED))
            .with_width(1.6)
            .with_line_cap(LineCap::Round)
            .with_line_join(LineJoin::Round);
        frame.stroke(&path, stroke);
        vec![frame.into_geometry()]
    }
}
