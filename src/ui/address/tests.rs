use super::*;

fn place(id: u32, name: &str) -> Place {
    Place {
        id,
        name: name.to_owned(),
        area: None,
    }
}

fn building(name: &str, groups: &[&str]) -> Building {
    Building {
        name: name.to_owned(),
        groups: groups.iter().map(ToString::to_string).collect(),
    }
}

/// Runs the messages in order; returns whether the last one asked to save.
fn run(config: &mut Config, search: &mut Option<Search>, msgs: Vec<Msg>) -> bool {
    msgs.into_iter()
        .fold(false, |_, msg| update(config, search, msg).0)
}

#[test]
fn late_results_for_a_step_left_behind_are_dropped() {
    let (mut config, mut search) = (Config::default(), None);
    let lviv = place(693, "Львів");
    run(
        &mut config,
        &mut search,
        vec![
            Msg::Find,
            Msg::Cities(Ok(vec![lviv.clone()])),
            Msg::PickPlace(lviv),
            Msg::Cancel,
            Msg::Find,
            Msg::Streets(693, Ok(vec![place(1, "Зелена")])),
        ],
    );
    let s = search.unwrap();
    assert!(matches!(s.step, Step::City));
    assert!(matches!(s.found, Found::Loading));
}

#[test]
fn picking_a_building_saves_the_address() {
    let (mut config, mut search) = (Config::default(), None);
    let saved = run(
        &mut config,
        &mut search,
        vec![
            Msg::Find,
            Msg::PickPlace(place(693, "Львів")),
            Msg::PickPlace(place(12783, "Шевченка Т.")),
            Msg::Buildings(12783, Ok(vec![building("406", &["1.1", "2.1"])])),
            Msg::Query("40".to_owned()),
            Msg::Submit,
            Msg::PickGroup("2.1".to_owned()),
        ],
    );
    assert!(saved);
    assert!(search.is_none());
    assert_eq!(config.group.as_deref(), Some("2.1"));
    let a = config.address.unwrap();
    assert_eq!(a.label(), "Шевченка Т., 406, Львів");
    assert_eq!(a.group.as_deref(), Some("2.1"));
}

#[test]
fn a_building_out_of_the_schedule_keeps_the_group() {
    let mut config = Config {
        group: Some("3.1".to_owned()),
        ..Config::default()
    };
    let mut search = None;
    run(
        &mut config,
        &mut search,
        vec![
            Msg::Find,
            Msg::PickPlace(place(693, "Львів")),
            Msg::PickPlace(place(1, "Зелена")),
            Msg::PickBuilding(building("2", &[])),
        ],
    );
    assert_eq!(config.group.as_deref(), Some("3.1"));
    assert_eq!(config.address.unwrap().group, None);
}
