use serde::Deserialize;

/// A city or a street: what the address search picks from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub id: u32,
    pub name: String,
    /// The community a city belongs to; tells apart villages with the same name.
    pub area: Option<String>,
}

/// A building and the schedule groups of its accounts, usually one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    pub name: String,
    pub groups: Vec<String>,
}

#[derive(Deserialize)]
pub(super) struct City {
    id: u32,
    name: String,
    otg: Option<Area>,
}

#[derive(Deserialize)]
struct Area {
    name: String,
}

#[derive(Deserialize)]
pub(super) struct Street {
    id: u32,
    name: String,
}

/// One electricity account; a building has one per flat.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Account {
    building_name: String,
    cherg_gpv: Option<String>,
}

impl From<City> for Place {
    fn from(c: City) -> Self {
        Self {
            id: c.id,
            name: c.name,
            area: c.otg.map(|a| a.name),
        }
    }
}

impl From<Street> for Place {
    fn from(s: Street) -> Self {
        Self {
            id: s.id,
            name: s.name,
            area: None,
        }
    }
}

/// Buildings in natural order ("2" before "10"), each with its sorted schedule groups.
/// Accounts outside the hourly schedule ("Не входить", "Інший ОСР") add no group.
pub(super) fn buildings(accounts: Vec<Account>) -> Vec<Building> {
    let mut buildings: Vec<Building> = Vec::new();
    for a in accounts {
        let i = if let Some(i) = buildings.iter().position(|b| b.name == a.building_name) {
            i
        } else {
            buildings.push(Building {
                name: a.building_name,
                groups: Vec::new(),
            });
            buildings.len() - 1
        };
        if let Some(g) = a.cherg_gpv.filter(|g| is_group(g))
            && !buildings[i].groups.contains(&g)
        {
            buildings[i].groups.push(g);
        }
    }
    for b in &mut buildings {
        b.groups.sort();
    }
    buildings.sort_by_cached_key(|b| natural_key(&b.name));
    buildings
}

fn is_group(s: &str) -> bool {
    matches!(s.as_bytes(), [a, b'.', b] if a.is_ascii_digit() && b.is_ascii_digit())
}

fn natural_key(name: &str) -> (u32, String) {
    let digits = name.len() - name.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let number = name[..digits].parse().unwrap_or(u32::MAX);
    (number, name[digits..].to_owned())
}

/// The names matching what was typed, best first, keeping the given order among equals:
/// names starting with it, then names with a word starting with it, then any containing it.
pub fn search<'a, T>(items: &'a [T], query: &str, name: impl Fn(&T) -> &str) -> Vec<&'a T> {
    let query = query.trim().to_lowercase();
    let mut found: Vec<(u8, &T)> = items
        .iter()
        .filter_map(|item| {
            let name = name(item).to_lowercase();
            let rank = if name.starts_with(&query) {
                0
            } else if name
                .split(|c: char| !c.is_alphanumeric())
                .any(|word| word.starts_with(&query))
            {
                1
            } else if name.contains(&query) {
                2
            } else {
                return None;
            };
            Some((rank, item))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, item)| item).collect()
}

/// The group the address has now: `current` while the building still has it, otherwise its
/// first group; `None` if the building is gone or out of the schedule.
pub fn regroup<'a>(current: Option<&'a str>, groups: &'a [String]) -> Option<&'a str> {
    current
        .filter(|c| groups.iter().any(|g| g == c))
        .or_else(|| groups.first().map(String::as_str))
}

#[cfg(test)]
mod tests;
