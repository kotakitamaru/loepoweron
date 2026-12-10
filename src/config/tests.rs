use super::*;

#[test]
fn old_config_gets_defaults() {
    let c: Config = toml::from_str(r#"group = "1.2""#).unwrap();
    assert_eq!(c.group.as_deref(), Some("1.2"));
    assert_eq!(c.remind_minutes, 15);
    assert_eq!(c.notify_changes, ChangeScope::MyGroup);
}

#[test]
fn round_trips() {
    let c = Config {
        notify_changes: ChangeScope::All,
        ..Config::default()
    };
    assert_eq!(
        toml::from_str::<Config>(&toml::to_string(&c).unwrap()).unwrap(),
        c
    );
}
