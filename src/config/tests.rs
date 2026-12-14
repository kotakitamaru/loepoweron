use super::*;

#[test]
fn old_config_gets_defaults() {
    let c: Config = toml::from_str(r#"group = "1.2""#).unwrap();
    assert_eq!(c.group.as_deref(), Some("1.2"));
    assert_eq!(c.remind_minutes, 15);
    assert_eq!(c.notify_changes, ChangeScope::MyGroup);
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

fn with_address(group: &str, address_group: Option<&str>) -> Config {
    Config {
        group: Some(group.to_owned()),
        address: Some(Address {
            city_id: 693,
            city: "Львів".to_owned(),
            street_id: 12783,
            street: "Шевченка Т.".to_owned(),
            building: "406".to_owned(),
            group: address_group.map(str::to_owned),
            checked: day(13),
        }),
        ..Config::default()
    }
}

fn groups(gs: &[&str]) -> Vec<String> {
    gs.iter().map(ToString::to_string).collect()
}

#[test]
fn recheck_follows_moved_group() {
    let mut c = with_address("1.1", Some("1.1"));
    let notice = c.recheck_address(&groups(&["2.1"]), day(14)).unwrap();
    assert_eq!(
        (notice.from.as_deref(), notice.to.as_deref()),
        (Some("1.1"), Some("2.1"))
    );
    assert_eq!(c.group.as_deref(), Some("2.1"));
    assert_eq!(c.group_notice, Some(notice));
    assert_eq!(c.address.unwrap().checked, day(14));
}

#[test]
fn recheck_keeps_group_picked_by_hand() {
    let mut c = with_address("3.2", Some("1.1"));
    assert!(c.recheck_address(&groups(&["2.1"]), day(14)).is_some());
    assert_eq!(c.group.as_deref(), Some("3.2"));
    assert_eq!(c.address.unwrap().group.as_deref(), Some("2.1"));
}

#[test]
fn recheck_without_change_only_marks_checked() {
    let mut c = with_address("1.1", Some("1.1"));
    assert_eq!(c.recheck_address(&groups(&["1.1", "2.1"]), day(14)), None);
    assert_eq!(c.group.as_deref(), Some("1.1"));
    assert_eq!(c.group_notice, None);
    assert_eq!(c.address.unwrap().checked, day(14));
}

#[test]
fn recheck_reports_leaving_the_schedule_once() {
    let mut c = with_address("1.1", Some("1.1"));
    let notice = c.recheck_address(&[], day(14)).unwrap();
    assert_eq!((notice.from.as_deref(), notice.to), (Some("1.1"), None));
    assert_eq!(c.group.as_deref(), Some("1.1"));
    assert_eq!(c.recheck_address(&[], day(15)), None);
}

#[test]
fn recheck_follows_address_back_into_the_schedule() {
    let mut c = with_address("1.1", None);
    let notice = c.recheck_address(&groups(&["4.2"]), day(14)).unwrap();
    assert_eq!((notice.from, notice.to.as_deref()), (None, Some("4.2")));
    assert_eq!(c.group.as_deref(), Some("4.2"));
    assert!(c.follows_address());
}

#[test]
fn round_trips() {
    let c = Config {
        notify_changes: ChangeScope::All,
        ..with_address("1.1", Some("2.1"))
    };
    assert_eq!(
        toml::from_str::<Config>(&toml::to_string(&c).unwrap()).unwrap(),
        c
    );
}
