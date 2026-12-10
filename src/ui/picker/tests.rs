use super::*;

#[test]
fn rgb_round_trips_through_hsv() {
    for rgb in [
        [0xf4, 0xb7, 0x40],
        [0, 0, 0],
        [255, 255, 255],
        [255, 0, 0],
        [0x3a, 0x7f, 0xd5],
        [0x80, 0x20, 0xc0],
    ] {
        assert_eq!(Hsv::from_rgb(rgb).to_rgb(), rgb, "{rgb:?}");
    }
}

#[test]
fn full_hue_turn_is_red() {
    let red = Hsv {
        h: 360.0,
        s: 1.0,
        v: 1.0,
    };
    assert_eq!(red.to_rgb(), [255, 0, 0]);
}

#[test]
fn hex_round_trips() {
    assert_eq!(parse_hex("#f4b740"), Some([0xf4, 0xb7, 0x40]));
    assert_eq!(to_hex([0xf4, 0xb7, 0x40]), "#f4b740");
    assert_eq!(parse_hex("f4b740"), None);
    assert_eq!(parse_hex("#f4b7"), None);
    assert_eq!(parse_hex("#zzzzzz"), None);
}
