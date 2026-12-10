use std::f32::consts::PI;

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform,
};

use crate::loe::schedule::Outage;
use crate::ui::{CARD, FAINT, MUTED, SLATE};

/// Rendered at twice the 48 px design size, so it stays sharp on high-DPI screens.
const SIZE: u32 = 96;
const TICKS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    PowerOff,
    PowerOn,
    /// A calendar showing the day's outages.
    Day(Vec<Outage>),
}

/// Non-premultiplied RGBA pixels.
pub struct Image {
    pub size: u32,
    pub rgba: Vec<u8>,
}

pub fn render(picture: &Picture, accent: [u8; 3]) -> Option<Image> {
    let mut pixmap = Pixmap::new(SIZE, SIZE)?;
    #[allow(clippy::cast_precision_loss)]
    let scale = Transform::from_scale(SIZE as f32 / 48.0, SIZE as f32 / 48.0);
    fill(
        &mut pixmap,
        &rounded_rect(0.0, 0.0, 48.0, 48.0, 10.0)?,
        CARD,
        1.0,
        scale,
    );

    // Icons are drawn on a 24-unit grid, shown 32 px wide in the middle.
    let icon = scale
        .pre_translate(8.0, 8.0)
        .pre_scale(4.0 / 3.0, 4.0 / 3.0);
    match picture {
        Picture::PowerOff => bulb(&mut pixmap, FAINT, icon)?,
        Picture::PowerOn => {
            fill(
                &mut pixmap,
                &PathBuilder::from_circle(12.0, 9.0, 7.5)?,
                accent,
                0.18,
                icon,
            );
            bulb(&mut pixmap, accent, icon)?;
        }
        Picture::Day(outages) => calendar(&mut pixmap, outages, accent, icon)?,
    }

    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    Some(Image { size: SIZE, rgba })
}

fn bulb(pixmap: &mut Pixmap, rgb: [u8; 3], t: Transform) -> Option<()> {
    const STEPS: u8 = 24;
    let mut glass = PathBuilder::new();
    for i in 0..=STEPS {
        let angle = (125.0 + 290.0 * f32::from(i) / f32::from(STEPS)) * PI / 180.0;
        let (x, y) = (12.0 + 6.0 * angle.cos(), 9.0 + 6.0 * angle.sin());
        if i == 0 {
            glass.move_to(x, y);
        } else {
            glass.line_to(x, y);
        }
    }
    glass.line_to(14.5, 16.0);
    glass.line_to(9.5, 16.0);
    glass.close();
    stroke(pixmap, &glass.finish()?, rgb, 1.8, t);

    let mut base = PathBuilder::new();
    base.move_to(9.0, 18.5);
    base.line_to(15.0, 18.5);
    base.move_to(10.0, 21.0);
    base.line_to(14.0, 21.0);
    stroke(pixmap, &base.finish()?, rgb, 1.8, t);
    Some(())
}

fn calendar(pixmap: &mut Pixmap, outages: &[Outage], accent: [u8; 3], t: Transform) -> Option<()> {
    stroke(
        pixmap,
        &rounded_rect(1.5, 3.5, 21.0, 17.0, 3.0)?,
        MUTED,
        1.4,
        t,
    );
    let mut rings = PathBuilder::new();
    rings.move_to(7.0, 1.5);
    rings.line_to(7.0, 5.5);
    rings.move_to(17.0, 1.5);
    rings.line_to(17.0, 5.5);
    stroke(pixmap, &rings.finish()?, MUTED, 1.4, t);

    for (i, off) in ticks(outages).into_iter().enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let x = 4.35 + i as f32 * 2.0;
        let tick = rounded_rect(x, 10.0, 1.3, 7.0, 0.65)?;
        fill(pixmap, &tick, if off { SLATE } else { accent }, 1.0, t);
    }
    Some(())
}

/// Splits the day into three-hour ticks; `true` where any outage falls in it.
fn ticks(outages: &[Outage]) -> [bool; TICKS] {
    std::array::from_fn(|i| {
        #[allow(clippy::cast_precision_loss)]
        let (from, to) = (i as f32 * 3.0, i as f32 * 3.0 + 3.0);
        outages
            .iter()
            .any(|o| o.from.hours() < to && o.to.hours() > from)
    })
}

#[allow(clippy::many_single_char_names)]
fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.quad_to(x + w, y, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.quad_to(x + w, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.quad_to(x, y + h, x, y + h - r);
    p.line_to(x, y + r);
    p.quad_to(x, y, x + r, y);
    p.close();
    p.finish()
}

fn paint([r, g, b]: [u8; 3], alpha: f32) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color(Color::from_rgba8(r, g, b, 255));
    paint.shader.apply_opacity(alpha);
    paint.anti_alias = true;
    paint
}

fn fill(pixmap: &mut Pixmap, path: &Path, rgb: [u8; 3], alpha: f32, t: Transform) {
    pixmap.fill_path(path, &paint(rgb, alpha), FillRule::Winding, t, None);
}

fn stroke(pixmap: &mut Pixmap, path: &Path, rgb: [u8; 3], width: f32, t: Transform) {
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    pixmap.stroke_path(path, &paint(rgb, 1.0), &stroke, t, None);
}

#[cfg(test)]
mod tests;
