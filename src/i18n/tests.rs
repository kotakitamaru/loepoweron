use super::*;

#[test]
fn fills_placeholders_in_order() {
    assert_eq!(
        fill("dark {}, in {}", &["17:00", "4 h"]),
        "dark 17:00, in 4 h"
    );
    assert_eq!(fill("на {} більше", &["1 год"]), "на 1 год більше");
    assert_eq!(fill("no placeholders", &["x"]), "no placeholders");
}

#[test]
fn templates_have_matching_placeholders() {
    let (en, uk) = (Lang::En.texts(), Lang::Uk.texts());
    let pairs = [
        (en.dark_in, uk.dark_in),
        (en.back_in, uk.back_in),
        (en.tooltip, uk.tooltip),
        (en.power_off_in, uk.power_off_in),
        (en.more_without_power, uk.more_without_power),
        (en.published, uk.published),
    ];
    for (e, u) in pairs {
        assert_eq!(
            e.matches("{}").count(),
            u.matches("{}").count(),
            "{e} / {u}"
        );
    }
}
