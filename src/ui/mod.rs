pub mod popup;
mod timeline;
pub mod tray;

use iced::Color;

const RED: [u8; 3] = [0xe0, 0x40, 0x40];
const GREEN: [u8; 3] = [0x40, 0xb0, 0x60];

fn color([r, g, b]: [u8; 3]) -> Color {
    Color::from_rgb8(r, g, b)
}
