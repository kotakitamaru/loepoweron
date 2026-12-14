use super::*;

fn account(building: &str, group: &str) -> Account {
    Account {
        building_name: building.to_owned(),
        cherg_gpv: Some(group.to_owned()),
    }
}

#[test]
fn buildings_collect_groups_in_natural_order() {
    let accounts = vec![
        account("10", "2.1"),
        account("2", "1.1"),
        account("10", "1.1"),
        account("10", "2.1"),
        account("2-А", "Не входить"),
        account("3", "Інший ОСР"),
    ];
    let names_and_groups: Vec<_> = buildings(accounts)
        .into_iter()
        .map(|b| (b.name, b.groups))
        .collect();
    assert_eq!(
        names_and_groups,
        [
            ("2".to_owned(), vec!["1.1".to_owned()]),
            ("2-А".to_owned(), vec![]),
            ("3".to_owned(), vec![]),
            ("10".to_owned(), vec!["1.1".to_owned(), "2.1".to_owned()]),
        ]
    );
}

#[test]
fn accounts_parse_from_api_json() {
    let json = r#"[{"id":205,"buildingName":"406","chergGpv":"1.1","chergGav":"15"},
                   {"id":206,"buildingName":"406","chergGpv":null}]"#;
    let accounts: Vec<Account> = serde_json::from_str(json).unwrap();
    assert_eq!(buildings(accounts)[0].groups, ["1.1"]);
}

#[test]
fn search_ranks_prefix_then_word_then_substring() {
    let streets = [
        "Зелена",
        "Шевченка Т.",
        "Тараса Шевченка",
        "Вишевченківська",
    ];
    let found: Vec<_> = search(&streets, "шевч", |s| s)
        .into_iter()
        .copied()
        .collect();
    assert_eq!(found, ["Шевченка Т.", "Тараса Шевченка", "Вишевченківська"]);
    assert_eq!(search(&streets, "", |s| s).len(), 4);
}

#[test]
fn regroup_keeps_current_group_while_building_has_it() {
    let groups = ["1.1".to_owned(), "2.1".to_owned()];
    assert_eq!(regroup(Some("2.1"), &groups), Some("2.1"));
    assert_eq!(regroup(Some("3.2"), &groups), Some("1.1"));
    assert_eq!(regroup(None, &groups), Some("1.1"));
    assert_eq!(regroup(Some("3.2"), &[]), None);
}
