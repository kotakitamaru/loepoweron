use chrono::Local;
use iced::widget::{button, column, operation, row, text, text_input};
use iced::{Element, Length, Task, alignment};

use super::{BORDER, FAINT, MUTED, TEXT, color, field_style, groups, small_button};
use crate::config::{Address, Config};
use crate::i18n::{Texts, fill};
use crate::loe::address::{Building, Place, search};
use crate::loe::api::Api;

const INPUT: &str = "address-search";
const SHOWN: usize = 6;
/// Longer lists (all cities, a big city's streets) suggest nothing until something is typed.
const BROWSABLE: usize = 500;

/// Picking an address one part at a time: city, street, building, then the group if the
/// building has several.
pub struct Search {
    step: Step,
    query: String,
    found: Found,
}

enum Step {
    City,
    Street(Place),
    Building(Place, Place),
    Group(Place, Place, Building),
}

enum Found {
    Loading,
    Failed(String),
    Places(Vec<Place>),
    Buildings(Vec<Building>),
}

#[derive(Debug, Clone)]
pub enum Msg {
    Find,
    Cancel,
    Remove,
    Query(String),
    Submit,
    Retry,
    Cities(Result<Vec<Place>, String>),
    /// The streets of the city with this id.
    Streets(u32, Result<Vec<Place>, String>),
    /// The buildings of the street with this id.
    Buildings(u32, Result<Vec<Building>, String>),
    PickPlace(Place),
    PickBuilding(Building),
    PickGroup(String),
}

/// Applies the change; returns whether `config` should be saved, and work to run.
pub fn update(config: &mut Config, search: &mut Option<Search>, msg: Msg) -> (bool, Task<Msg>) {
    let Some(s) = search else {
        return match msg {
            Msg::Find => {
                *search = Some(Search {
                    step: Step::City,
                    query: String::new(),
                    found: Found::Loading,
                });
                (false, Task::batch([load(&Step::City), focus()]))
            }
            Msg::Remove => {
                config.address = None;
                config.group_notice = None;
                (true, Task::none())
            }
            _ => (false, Task::none()),
        };
    };
    match msg {
        Msg::Cancel => *search = None,
        Msg::Query(q) => s.query = q,
        Msg::Retry => {
            s.found = Found::Loading;
            return (false, load(&s.step));
        }
        // Results for a step already left behind are dropped.
        Msg::Cities(result) if matches!(s.step, Step::City) => {
            s.found = result.map_or_else(Found::Failed, Found::Places);
        }
        Msg::Streets(city, result) if matches!(&s.step, Step::Street(c) if c.id == city) => {
            s.found = result.map_or_else(Found::Failed, Found::Places);
        }
        Msg::Buildings(street, result) if matches!(&s.step, Step::Building(_, st) if st.id == street) =>
        {
            s.found = result.map_or_else(Found::Failed, Found::Buildings);
        }
        Msg::Submit => {
            let first = match &s.found {
                Found::Places(places) => matches(places, &s.query, |p| &p.name)
                    .first()
                    .map(|p| Msg::PickPlace((*p).clone())),
                Found::Buildings(buildings) => matches(buildings, &s.query, |b| &b.name)
                    .first()
                    .map(|b| Msg::PickBuilding((*b).clone())),
                Found::Loading | Found::Failed(_) => None,
            };
            if let Some(msg) = first {
                return update(config, search, msg);
            }
        }
        Msg::PickPlace(place) => {
            s.step = match std::mem::replace(&mut s.step, Step::City) {
                Step::City => Step::Street(place),
                Step::Street(city) => Step::Building(city, place),
                step => step,
            };
            s.query.clear();
            s.found = Found::Loading;
            return (false, Task::batch([load(&s.step), focus()]));
        }
        Msg::PickBuilding(building) => {
            if let Step::Building(city, street) = std::mem::replace(&mut s.step, Step::City) {
                if building.groups.len() > 1 {
                    s.step = Step::Group(city, street, building);
                } else {
                    let group = building.groups.first().cloned();
                    return (
                        finish(config, search, city, street, building, group),
                        Task::none(),
                    );
                }
            }
        }
        Msg::PickGroup(group) => {
            if let Step::Group(city, street, building) = std::mem::replace(&mut s.step, Step::City)
            {
                return (
                    finish(config, search, city, street, building, Some(group)),
                    Task::none(),
                );
            }
        }
        Msg::Find | Msg::Remove | Msg::Cities(_) | Msg::Streets(..) | Msg::Buildings(..) => {}
    }
    (false, Task::none())
}

fn finish(
    config: &mut Config,
    search: &mut Option<Search>,
    city: Place,
    street: Place,
    building: Building,
    group: Option<String>,
) -> bool {
    config.address = Some(Address {
        city_id: city.id,
        city: city.name,
        street_id: street.id,
        street: street.name,
        building: building.name,
        group: group.clone(),
        checked: Local::now().date_naive(),
    });
    if group.is_some() {
        config.group = group;
    }
    config.group_notice = None;
    *search = None;
    true
}

// Blocking HTTP; iced runs the future on its thread pool, like the schedule fetch.
#[allow(clippy::unused_async)]
async fn fetch<T>(get: impl FnOnce(&Api) -> anyhow::Result<T>) -> Result<T, String> {
    Api::new()
        .and_then(|api| get(&api))
        .map_err(|e| format!("{e:#}"))
}

/// Fetches the list the step picks from.
fn load(step: &Step) -> Task<Msg> {
    match step {
        Step::City => Task::perform(fetch(Api::cities), Msg::Cities),
        Step::Street(city) => {
            let id = city.id;
            Task::perform(fetch(move |api| api.streets(id)), move |r| {
                Msg::Streets(id, r)
            })
        }
        Step::Building(city, street) => {
            let (c, st) = (city.id, street.id);
            Task::perform(fetch(move |api| api.buildings(c, st)), move |r| {
                Msg::Buildings(st, r)
            })
        }
        Step::Group(..) => Task::none(),
    }
}

fn focus() -> Task<Msg> {
    operation::focus(INPUT)
}

/// The best few names matching what was typed.
fn matches<'a, T>(items: &'a [T], query: &str, name: impl Fn(&T) -> &str) -> Vec<&'a T> {
    if query.trim().is_empty() && items.len() > BROWSABLE {
        return Vec::new();
    }
    let mut found = search(items, query, name);
    found.truncate(SHOWN);
    found
}

/// The saved address with Change and Remove, or a button to look one up; or the search.
pub fn view<'a>(
    config: &'a Config,
    search: Option<&'a Search>,
    t: &'static Texts,
    accent: [u8; 3],
) -> Element<'a, Msg> {
    if let Some(s) = search {
        return search_view(s, t, accent);
    }
    let Some(a) = &config.address else {
        return small_button(t.find_by_address, Some(Msg::Find)).into();
    };
    let note = match &a.group {
        None => t.out_of_schedule.to_owned(),
        Some(g) if config.follows_address() => fill(t.follows_address, &[g]),
        Some(g) => fill(
            t.picked_by_hand,
            &[g, config.group.as_deref().unwrap_or("—")],
        ),
    };
    column![
        row![
            text(a.label()).size(13).width(Length::Fill),
            small_button(t.change, Some(Msg::Find)),
            small_button(t.remove, Some(Msg::Remove)),
        ]
        .spacing(6)
        .align_y(alignment::Vertical::Center),
        text(note).size(12).color(color(FAINT)),
    ]
    .spacing(4)
    .into()
}

fn search_view<'a>(s: &'a Search, t: &'static Texts, accent: [u8; 3]) -> Element<'a, Msg> {
    let (chosen, hint) = match &s.step {
        Step::City => (Vec::new(), t.city_hint),
        Step::Street(city) => (vec![city.name.as_str()], t.street_hint),
        Step::Building(city, street) | Step::Group(city, street, _) => (
            vec![city.name.as_str(), street.name.as_str()],
            t.building_hint,
        ),
    };
    let mut col = column![].spacing(8);
    if !chosen.is_empty() {
        col = col.push(text(chosen.join(" › ")).size(12).color(color(MUTED)));
    }

    if let Step::Group(_, _, building) = &s.step {
        let cells = building
            .groups
            .iter()
            .map(|g| groups::cell(g, false, Msg::PickGroup(g.clone()), accent));
        col = col
            .push(text(t.pick_your_group).size(13).color(color(MUTED)))
            .push(row(cells).spacing(6));
    } else {
        col = col
            .push(
                text_input(hint, &s.query)
                    .id(INPUT)
                    .on_input(Msg::Query)
                    .on_submit(Msg::Submit)
                    .size(13)
                    .padding([6, 10])
                    .style(field_style(accent, true, true)),
            )
            .push(results(s, t));
    }
    col.push(small_button(t.cancel, Some(Msg::Cancel))).into()
}

fn results<'a>(s: &'a Search, t: &'static Texts) -> Element<'a, Msg> {
    let note = |line: String| text(line).size(12).color(color(FAINT)).into();
    let rows: Vec<Element<_>> = match &s.found {
        Found::Loading => return note(t.loading.to_owned()),
        Found::Failed(e) => {
            return column![
                note(fill(t.cannot_load_addresses, &[e])),
                small_button(t.try_again, Some(Msg::Retry)),
            ]
            .spacing(6)
            .into();
        }
        Found::Places(places) => matches(places, &s.query, |p| &p.name)
            .into_iter()
            .map(|p| {
                let area = p.area.as_deref().unwrap_or_default();
                option(&p.name, area, Msg::PickPlace(p.clone()))
            })
            .collect(),
        Found::Buildings(buildings) => {
            let shown = matches(buildings, &s.query, |b| &b.name);
            let mut rows: Vec<_> = shown
                .iter()
                .map(|b| {
                    let groups = if b.groups.is_empty() {
                        "—".to_owned()
                    } else {
                        b.groups.join(", ")
                    };
                    option(&b.name, groups, Msg::PickBuilding((*b).clone()))
                })
                .collect();
            if shown.iter().any(|b| b.groups.is_empty()) {
                rows.push(note(format!("— {}", t.not_in_schedule)));
            }
            rows
        }
    };
    if rows.is_empty() && !s.query.trim().is_empty() {
        return note(t.nothing_found.to_owned());
    }
    column(rows).spacing(2).into()
}

/// One suggestion: the name, with a faint detail on the right.
fn option<'a>(name: &'a str, detail: impl text::IntoFragment<'a>, pick: Msg) -> Element<'a, Msg> {
    button(
        row![
            text(name).size(13).width(Length::Fill),
            text(detail).size(11).color(color(FAINT)),
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding([5, 8])
    .on_press(pick)
    .style(move |_, status| button::Style {
        background: matches!(status, button::Status::Hovered).then(|| color(BORDER).into()),
        text_color: color(TEXT),
        border: iced::Border {
            radius: 6.0.into(),
            ..iced::Border::default()
        },
        ..button::Style::default()
    })
    .into()
}

#[cfg(test)]
mod tests;
