use iced::widget::canvas::{self, Event, Frame, Geometry, Path, Stroke, gradient::Linear};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};

use super::color;

const SQUARE_H: f32 = 140.0;
const GAP: f32 = 10.0;
const HUE_H: f32 = 14.0;
pub const HEIGHT: f32 = SQUARE_H + GAP + HUE_H;

/// Hue in degrees (0–360), saturation and value in 0–1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

#[allow(clippy::many_single_char_names, clippy::float_cmp)]
impl Hsv {
    pub fn from_rgb(rgb: [u8; 3]) -> Self {
        let [r, g, b] = rgb.map(|c| f32::from(c) / 255.0);
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if delta == 0.0 {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let s = if max == 0.0 { 0.0 } else { delta / max };
        Self { h, s, v: max }
    }

    pub fn to_rgb(self) -> [u8; 3] {
        let c = self.v * self.s;
        let h = self.h.rem_euclid(360.0) / 60.0;
        let x = c * (1.0 - (h % 2.0 - 1.0).abs());
        let (r, g, b) = match h {
            h if h < 1.0 => (c, x, 0.0),
            h if h < 2.0 => (x, c, 0.0),
            h if h < 3.0 => (0.0, c, x),
            h if h < 4.0 => (0.0, x, c),
            h if h < 5.0 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        let m = self.v - c;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        [r, g, b].map(|c| ((c + m) * 255.0).round().clamp(0.0, 255.0) as u8)
    }
}

pub fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let digits = hex.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let [_, rgb @ ..] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(rgb)
}

pub fn to_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[derive(Debug, Clone, Copy)]
pub enum Area {
    Square,
    Hue,
}

/// A saturation/brightness square with a hue bar under it.
pub struct Picker<M> {
    pub hsv: Hsv,
    pub on_change: fn(Hsv) -> M,
    pub on_release: M,
}

impl<M: Clone> canvas::Program<M> for Picker<M> {
    /// The area being dragged.
    type State = Option<Area>;

    fn update(
        &self,
        drag: &mut Option<Area>,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let p = cursor.position_in(bounds)?;
                *drag = Some(if p.y < SQUARE_H + GAP / 2.0 {
                    Area::Square
                } else {
                    Area::Hue
                });
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if drag.is_some() => {}
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if drag.take().is_some() =>
            {
                return Some(canvas::Action::publish(self.on_release.clone()).and_capture());
            }
            _ => return None,
        }
        let p = cursor.position()?;
        let x = ((p.x - bounds.x) / bounds.width).clamp(0.0, 1.0);
        let hsv = match (*drag)? {
            Area::Square => Hsv {
                s: x,
                v: 1.0 - ((p.y - bounds.y) / SQUARE_H).clamp(0.0, 1.0),
                ..self.hsv
            },
            Area::Hue => Hsv {
                h: x * 360.0,
                ..self.hsv
            },
        };
        Some(canvas::Action::publish((self.on_change)(hsv)).and_capture())
    }

    fn draw(
        &self,
        _drag: &Option<Area>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let pure = Hsv {
            s: 1.0,
            v: 1.0,
            ..self.hsv
        };

        let square = Path::rounded_rectangle(Point::ORIGIN, Size::new(w, SQUARE_H), 6.0.into());
        let across = Linear::new(Point::ORIGIN, Point::new(w, 0.0))
            .add_stop(0.0, Color::WHITE)
            .add_stop(1.0, color(pure.to_rgb()));
        let down = Linear::new(Point::ORIGIN, Point::new(0.0, SQUARE_H))
            .add_stop(0.0, Color::TRANSPARENT)
            .add_stop(1.0, Color::BLACK);
        frame.fill(&square, across);
        frame.fill(&square, down);

        let top = SQUARE_H + GAP;
        let bar = Path::rounded_rectangle(
            Point::new(0.0, top),
            Size::new(w, HUE_H),
            (HUE_H / 2.0).into(),
        );
        let hues = (0..=6u8).fold(Linear::new(Point::ORIGIN, Point::new(w, 0.0)), |g, i| {
            let h = Hsv {
                h: f32::from(i) * 60.0,
                s: 1.0,
                v: 1.0,
            };
            g.add_stop(f32::from(i) / 6.0, color(h.to_rgb()))
        });
        frame.fill(&bar, hues);

        let square_at = Point::new(self.hsv.s * w, (1.0 - self.hsv.v) * SQUARE_H);
        marker(&mut frame, square_at, self.hsv.to_rgb());
        let hue_at = Point::new(self.hsv.h / 360.0 * w, top + HUE_H / 2.0);
        marker(&mut frame, hue_at, pure.to_rgb());
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _drag: &Option<Area>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}

fn marker(frame: &mut Frame, at: Point, rgb: [u8; 3]) {
    let dot = Path::circle(at, 7.0);
    frame.fill(&dot, color(rgb));
    frame.stroke(
        &dot,
        Stroke::default().with_color(Color::WHITE).with_width(2.0),
    );
    frame.stroke(
        &Path::circle(at, 8.5),
        Stroke::default()
            .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.35))
            .with_width(1.0),
    );
}

#[cfg(test)]
mod tests;
