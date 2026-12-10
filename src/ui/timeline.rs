use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, alignment, mouse};

use super::{GREEN, RED, color};
use crate::loe::schedule::{Outage, Time};

pub const HEIGHT: f32 = 34.0;
const BAR_HEIGHT: f32 = 18.0;

pub struct Timeline {
    pub outages: Vec<Outage>,
    pub now: Option<Time>,
}

impl<Message> canvas::Program<Message> for Timeline {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let width = bounds.width;
        let x = |t: Time| width * t.day_fraction();
        let weak = theme.extended_palette().background.strong.color;

        frame.fill(
            &Path::rounded_rectangle(Point::ORIGIN, Size::new(width, BAR_HEIGHT), 3.0.into()),
            color(GREEN),
        );
        for o in &self.outages {
            let (from, to) = (x(o.from), x(o.to));
            frame.fill_rectangle(
                Point::new(from, 0.0),
                Size::new(to - from, BAR_HEIGHT),
                color(RED),
            );
        }

        for hour in (0..=24).step_by(6) {
            let px = x(Time::from_hours(hour));
            frame.stroke(
                &Path::line(Point::new(px, BAR_HEIGHT), Point::new(px, BAR_HEIGHT + 3.0)),
                Stroke::default().with_color(weak).with_width(1.0),
            );
            let align_x = match hour {
                0 => alignment::Horizontal::Left,
                24 => alignment::Horizontal::Right,
                _ => alignment::Horizontal::Center,
            };
            frame.fill_text(Text {
                content: hour.to_string(),
                position: Point::new(px, BAR_HEIGHT + 3.0),
                color: weak,
                size: 10.0.into(),
                align_x: align_x.into(),
                ..Text::default()
            });
        }

        if let Some(now) = self.now {
            let px = x(now);
            frame.stroke(
                &Path::line(Point::new(px, 0.0), Point::new(px, BAR_HEIGHT)),
                Stroke::default().with_color(Color::WHITE).with_width(2.0),
            );
        }
        vec![frame.into_geometry()]
    }
}
