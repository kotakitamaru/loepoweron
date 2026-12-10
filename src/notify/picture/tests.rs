use super::*;
use chrono::NaiveTime;

fn outage(from: u32, to: u32) -> Outage {
    Outage {
        from: NaiveTime::from_hms_opt(from, 0, 0).unwrap().into(),
        to: NaiveTime::from_hms_opt(to, 0, 0).unwrap().into(),
    }
}

#[test]
fn ticks_mark_outage_hours() {
    let t = ticks(&[outage(8, 10), outage(17, 20)]);
    assert_eq!(t, [false, false, true, true, false, true, true, false]);
}

#[test]
fn renders_every_picture() {
    for p in [
        Picture::PowerOff,
        Picture::PowerOn,
        Picture::Day(vec![outage(0, 3)]),
    ] {
        let image = render(&p, crate::ui::AMBER).unwrap();
        assert_eq!(image.rgba.len(), (SIZE * SIZE * 4) as usize);
    }
}
