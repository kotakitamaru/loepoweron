use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, path::Arc};
use iced::{Point, Radians, Rectangle, Renderer, Theme, mouse};

use super::{FAINT, color};

pub const SIZE: f32 = 22.0;

pub struct Bulb {
    pub lit: bool,
    pub accent: [u8; 3],
}

impl<Message> canvas::Program<Message> for Bulb {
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
        let s = bounds.width / 24.0;
        let p = |x: f32, y: f32| Point::new(x * s, y * s);

        let glass = Path::new(|b| {
            b.arc(Arc {
                center: p(12.0, 9.0),
                radius: 6.0 * s,
                start_angle: Radians(125f32.to_radians()),
                end_angle: Radians(415f32.to_radians()),
            });
            b.line_to(p(14.5, 16.0));
            b.line_to(p(9.5, 16.0));
            b.close();
        });
        let base = Path::new(|b| {
            b.move_to(p(9.0, 18.5));
            b.line_to(p(15.0, 18.5));
            b.move_to(p(10.0, 21.0));
            b.line_to(p(14.0, 21.0));
        });
        let stroke = Stroke::default()
            .with_color(color(if self.lit { self.accent } else { FAINT }))
            .with_width(1.8)
            .with_line_cap(canvas::LineCap::Round)
            .with_line_join(canvas::LineJoin::Round);
        frame.stroke(&glass, stroke);
        frame.stroke(&base, stroke);
        vec![frame.into_geometry()]
    }
}
