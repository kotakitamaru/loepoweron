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
