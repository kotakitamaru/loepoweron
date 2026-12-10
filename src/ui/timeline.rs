use iced::alignment::Vertical;
use iced::font::Weight;
use iced::widget::canvas::{self, Frame, Geometry, LineDash, Path, Stroke, Text};
use iced::{Color, Font, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};

use super::{AMBER, CARD, FAINT, MUTED, SLATE, TEXT, color};
use crate::loe::schedule::{Outage, Time};

const TICK_W: f32 = 8.0;
const TICK_H: f32 = 20.0;
const POINTER_H: f32 = 22.0;
const BRACKET_H: f32 = 26.0;
const GAP: f32 = 4.0;
const PAST_ALPHA: f32 = 0.35;
const LABEL_W: f32 = 31.0;
const LABEL_GAP: f32 = 4.0;
const ROW_H: f32 = 13.0;

pub const WIDTH: f32 = 300.0;

/// `outages` is `None` while the day's schedule is not published.
pub struct Timeline {
    pub outages: Option<Vec<Outage>>,
    pub now: Option<Time>,
}

impl Timeline {
    pub fn height(&self) -> f32 {
        let brackets = self.outages.as_ref().map_or(0.0, |outages| {
            let now = self.now.map(Time::hours);
            let rows = label_rows(&Layout::new(WIDTH), outages, now)
                .into_iter()
                .max()
                .unwrap_or(0);
            GAP + BRACKET_H + f32::from(rows) * ROW_H
        });
        POINTER_H + GAP + TICK_H + brackets
    }

    fn hover_label(&self, hour: f32) -> Option<String> {
        self.outages.as_ref()?;
        Some(format!("{hour:02.0}:00"))
    }
}

struct Layout {
    step: f32,
    width: f32,
}

impl Layout {
    fn new(width: f32) -> Self {
        Self {
            step: (width - TICK_W) / 23.0,
            width,
        }
    }

    fn hour_at(&self, x: f32) -> f32 {
        ((x - TICK_W / 2.0) / self.step).round().clamp(0.0, 23.0)
    }

    fn center(&self, hour: f32) -> f32 {
        TICK_W / 2.0 + hour * self.step
    }

    fn start_x(&self, hours: f32) -> f32 {
        let h = hours.floor();
        self.center(h) - TICK_W / 2.0 + (hours - h) * TICK_W
    }

    fn end_x(&self, hours: f32) -> f32 {
        if hours.fract() == 0.0 {
            self.center(hours - 1.0) + TICK_W / 2.0
        } else {
            self.start_x(hours)
        }
    }
}

impl<Message> canvas::Program<Message> for Timeline {
    /// The hovered hour.
    type State = Option<f32>;

    fn update(
        &self,
        hovered: &mut Option<f32>,
        _event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Message>> {
        let layout = Layout::new(bounds.width);
        let hour = cursor.position_in(bounds).map(|p| layout.hour_at(p.x));
        (hour != *hovered).then(|| {
            *hovered = hour;
            canvas::Action::request_redraw()
        })
    }

    fn draw(
        &self,
        hovered: &Option<f32>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let layout = Layout::new(bounds.width);
        let now = self.now.map(Time::hours);
        let top = POINTER_H + GAP;

        let hover = hovered.and_then(|h| Some((h, self.hover_label(h)?)));
        if let Some((h, label)) = &hover {
            pointer(&mut frame, &layout, layout.center(*h), label, MUTED);
        } else if let Some(t) = self.now {
            pointer(
                &mut frame,
                &layout,
                layout.center(t.hours().floor()),
                &t.to_string(),
                TEXT,
            );
        }

        match &self.outages {
            Some(outages) => {
                ticks(
                    &mut frame,
                    &layout,
                    top,
                    outages,
                    now,
                    hover.map(|(h, _)| h),
                );
                brackets(&mut frame, &layout, top + TICK_H + GAP, outages, now);
            }
            None => placeholder_ticks(&mut frame, &layout, top),
        }
        vec![frame.into_geometry()]
    }
}

fn tick(layout: &Layout, hour: f32, top: f32) -> (Rectangle, Path) {
    let rect = Rectangle::new(
        Point::new(layout.center(hour) - TICK_W / 2.0, top),
        Size::new(TICK_W, TICK_H),
    );
    let path = Path::rounded_rectangle(rect.position(), rect.size(), (TICK_W / 2.0).into());
    (rect, path)
}

fn ticks(
    frame: &mut Frame,
    layout: &Layout,
    top: f32,
    outages: &[Outage],
    now: Option<f32>,
    hovered: Option<f32>,
) {
    let current = now.map(f32::floor);
    for h in (0..24u8).map(f32::from) {
        let (rect, path) = tick(layout, h, top);
        let past = current.is_some_and(|c| h < c);
        for (from, to, off) in pieces(h, outages) {
            let fill = shade(if off { SLATE } else { AMBER }, past);
            if (from, to) == (0.0, 1.0) {
                frame.fill(&path, fill);
            } else {
                frame.fill(&pill_slice(rect, from, to), fill);
            }
        }

        let ring = if hovered == Some(h) {
            Some(MUTED)
        } else if hovered.is_none() && current == Some(h) {
            Some(TEXT)
        } else {
            None
        };
        if let Some(rgb) = ring {
            let path = Path::rounded_rectangle(
                Point::new(rect.x - 2.75, rect.y - 2.75),
                Size::new(TICK_W + 5.5, TICK_H + 5.5),
                6.75.into(),
            );
            frame.stroke(
                &path,
                Stroke::default().with_color(color(rgb)).with_width(1.5),
            );
        }
    }
}

/// Splits the hour starting at `h` into `(from, to, is_outage)` fractions of that hour.
fn pieces(h: f32, outages: &[Outage]) -> Vec<(f32, f32, bool)> {
    let mut off: Vec<_> = outages
        .iter()
        .map(|o| (o.from.hours().max(h) - h, o.to.hours().min(h + 1.0) - h))
        .filter(|(a, b)| b > a)
        .collect();
    off.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut pieces = Vec::new();
    let mut at = 0.0;
    for (a, b) in off {
        if a > at {
            pieces.push((at, a, false));
        }
        pieces.push((a, b, true));
        at = b;
    }
    if at < 1.0 {
        pieces.push((at, 1.0, false));
    }
    pieces
}

/// The part of a vertical pill between horizontal fractions `from..to` of its width.
fn pill_slice(rect: Rectangle, from: f32, to: f32) -> Path {
    const STEPS: u8 = 12;
    let r = rect.width / 2.0;
    let (cx, top_cy, bottom_cy) = (rect.center_x(), rect.y + r, rect.y + rect.height - r);
    let (a, b) = (rect.x + from * rect.width, rect.x + to * rect.width);
    let cap = |x: f32| (r * r - (x - cx).powi(2)).max(0.0).sqrt();
    let xs = (0..=STEPS).map(move |i| a + (b - a) * f32::from(i) / f32::from(STEPS));
    Path::new(|p| {
        p.move_to(Point::new(a, top_cy - cap(a)));
        for x in xs.clone() {
            p.line_to(Point::new(x, top_cy - cap(x)));
        }
        for x in xs.rev() {
            p.line_to(Point::new(x, bottom_cy + cap(x)));
        }
        p.close();
    })
}

fn placeholder_ticks(frame: &mut Frame, layout: &Layout, top: f32) {
    let stroke = Stroke {
        line_dash: LineDash {
            segments: &[2.0, 2.0],
            offset: 0,
        },
        ..Stroke::default().with_color(color(SLATE)).with_width(1.0)
    };
    for h in (0..24u8).map(f32::from) {
        frame.stroke(&tick(layout, h, top).1, stroke);
    }
}

fn pointer(frame: &mut Frame, layout: &Layout, x: f32, label: &str, rgb: [u8; 3]) {
    #[allow(clippy::cast_precision_loss)]
    let half = label.chars().count() as f32 * 3.1;
    let text_x = x.clamp(half, (layout.width - half).max(half));
    frame.fill_text(label_text(
        label,
        Point::new(text_x, 0.0),
        11.0,
        rgb,
        Weight::Semibold,
        alignment::Horizontal::Center,
    ));
    let arrow = Path::new(|b| {
        b.move_to(Point::new(x - 5.0, 14.0));
        b.line_to(Point::new(x + 5.0, 14.0));
        b.line_to(Point::new(x, 20.0));
        b.close();
    });
    frame.fill(&arrow, color(rgb));
}

/// Label row of each outage. Both times of an outage share a row; upcoming outages are
/// placed first, so a past outage is the one moved down when their labels would overlap.
fn label_rows(layout: &Layout, outages: &[Outage], now: Option<f32>) -> Vec<u8> {
    let is_past = |o: &Outage| now.is_some_and(|n| o.to.hours() <= n);
    let mut order: Vec<usize> = (0..outages.len()).collect();
    order.sort_by_key(|&i| is_past(&outages[i]));

    let mut placed: Vec<(f32, f32, u8)> = Vec::new();
    let mut rows = vec![0; outages.len()];
    for i in order {
        let o = &outages[i];
        let lo = layout.start_x(o.from.hours()) - LABEL_W;
        let hi = layout.end_x(o.to.hours()) + LABEL_W;
        let row = (0..=u8::MAX)
            .find(|&r| {
                placed
                    .iter()
                    .filter(|p| p.2 == r)
                    .all(|&(a, b, _)| hi + LABEL_GAP <= a || lo >= b + LABEL_GAP)
            })
            .unwrap_or(0);
        placed.push((lo, hi, row));
        rows[i] = row;
    }
    rows
}

fn brackets(frame: &mut Frame, layout: &Layout, top: f32, outages: &[Outage], now: Option<f32>) {
    let rows = label_rows(layout, outages, now);
    let mut taken = Vec::new();
    for (o, row) in outages.iter().zip(rows) {
        let (left, right) = (layout.start_x(o.from.hours()), layout.end_x(o.to.hours()));
        let past = now.is_some_and(|n| o.to.hours() <= n);
        let (line, label) = if past { (FAINT, FAINT) } else { (MUTED, TEXT) };

        let shape = Path::new(|b| {
            b.move_to(Point::new(left, top + 2.0));
            b.line_to(Point::new(left, top + 6.5));
            b.line_to(Point::new(right, top + 6.5));
            b.line_to(Point::new(right, top + 2.0));
        });
        frame.stroke(
            &shape,
            Stroke::default().with_color(color(line)).with_width(1.5),
        );

        let y = |row: u8| top + 9.0 + f32::from(row) * ROW_H;
        frame.fill_text(label_text(
            &o.from.to_string(),
            Point::new(left, y(row)),
            11.0,
            label,
            Weight::Semibold,
            alignment::Horizontal::Right,
        ));
        frame.fill_text(label_text(
            &o.to.to_string(),
            Point::new(right, y(row)),
            11.0,
            label,
            Weight::Semibold,
            alignment::Horizontal::Left,
        ));
        if row == 0 {
            taken.push((left - LABEL_W, right + LABEL_W));
        }
    }

    let scale = [
        (0, 0.0, alignment::Horizontal::Left),
        (6, layout.center(6.0), alignment::Horizontal::Center),
        (12, layout.center(12.0), alignment::Horizontal::Center),
        (18, layout.center(18.0), alignment::Horizontal::Center),
        (24, layout.width, alignment::Horizontal::Right),
    ];
    for (hour, x, align) in scale {
        let (lo, hi) = match align {
            alignment::Horizontal::Left => (x, x + 14.0),
            alignment::Horizontal::Right => (x - 14.0, x),
            alignment::Horizontal::Center => (x - 8.0, x + 8.0),
        };
        if taken
            .iter()
            .all(|&(a, b)| hi + LABEL_GAP <= a || lo >= b + LABEL_GAP)
        {
            frame.fill_text(label_text(
                &format!("{hour:02}"),
                Point::new(x, top + 10.0),
                10.0,
                FAINT,
                Weight::Normal,
                align,
            ));
        }
    }
}

/// Past hours are drawn as if faded into the card, without transparency.
fn shade(rgb: [u8; 3], past: bool) -> Color {
    let c = color(rgb);
    if !past {
        return c;
    }
    let bg = color(CARD);
    let mix = |fg: f32, bg: f32| fg * PAST_ALPHA + bg * (1.0 - PAST_ALPHA);
    Color::from_rgb(mix(c.r, bg.r), mix(c.g, bg.g), mix(c.b, bg.b))
}

fn label_text(
    content: &str,
    position: Point,
    size: f32,
    rgb: [u8; 3],
    weight: Weight,
    align_x: alignment::Horizontal,
) -> Text {
    Text {
        content: content.to_owned(),
        position,
        color: color(rgb),
        size: size.into(),
        font: Font {
            weight,
            ..Font::DEFAULT
        },
        align_x: align_x.into(),
        align_y: Vertical::Top,
        ..Text::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loe::schedule::parse;

    fn outages(line: &str) -> Vec<Outage> {
        let html = format!(
            "<p>Графік погодинних відключень на 10.12.2026</p>\
             <p>Інформація станом на 13:11 10.12.2026</p><p>Група 6.2. {line}</p>"
        );
        parse(&html).unwrap().unwrap().groups["6.2"].clone()
    }

    #[test]
    fn close_outages_get_separate_rows() {
        let o = outages("Електроенергії немає з 13:00 до 13:30, з 15:00 до 17:00.");
        assert_eq!(label_rows(&Layout::new(WIDTH), &o, None), vec![0, 1]);
    }

    #[test]
    fn upcoming_outage_keeps_first_row() {
        let o = outages("Електроенергії немає з 13:00 до 13:30, з 15:00 до 17:00.");
        assert_eq!(label_rows(&Layout::new(WIDTH), &o, Some(13.5)), vec![1, 0]);
    }

    #[test]
    fn distant_outages_share_a_row() {
        let o = outages("Електроенергії немає з 07:30 до 10:00, з 17:00 до 20:00.");
        assert_eq!(label_rows(&Layout::new(WIDTH), &o, None), vec![0, 0]);
    }

    #[test]
    fn splits_half_hours() {
        let o = outages("Електроенергії немає з 13:00 до 13:30, з 15:00 до 17:00.");
        assert_eq!(pieces(13.0, &o), vec![(0.0, 0.5, true), (0.5, 1.0, false)]);
        assert_eq!(pieces(15.0, &o), vec![(0.0, 1.0, true)]);
        assert_eq!(pieces(14.0, &o), vec![(0.0, 1.0, false)]);
    }
}
