use super::*;

fn names(json: &str) -> Vec<String> {
    let list: List<Street> = serde_json::from_str(json).unwrap();
    let (List::Plain(items) | List::Collection { members: items }) = list;
    items.into_iter().map(|s| Place::from(s).name).collect()
}

#[test]
fn reads_plain_array() {
    assert_eq!(names(r#"[{"id":1,"name":"Наукова"}]"#), ["Наукова"]);
}

#[test]
fn reads_json_ld_collection() {
    let json = r#"{"@context":"/api/contexts/PwStreet","hydra:totalItems":1,
        "hydra:member":[{"@id":"/api/pw_streets/12446","@type":"PwStreet","id":12446,
        "city":"/api/pw_cities/693","name":"Наукова"}]}"#;
    assert_eq!(names(json), ["Наукова"]);
}
