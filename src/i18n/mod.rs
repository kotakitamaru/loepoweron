mod en;
mod uk;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Uk,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::En, Self::Uk];

    pub fn texts(self) -> &'static Texts {
        match self {
            Self::En => &en::TEXTS,
            Self::Uk => &uk::TEXTS,
        }
    }
}

/// All user-facing text. `{}` marks where a value goes; see [`fill`].
#[derive(Debug, PartialEq, Eq)]
pub struct Texts {
    pub language_name: &'static str,
    pub app: &'static str,

    pub lights_on: &'static str,
    pub lights_off: &'static str,
    pub no_schedule: &'static str,
    pub no_schedule_detail: &'static str,
    pub no_outages: &'static str,
    pub dark_in: &'static str,
    pub dark_tomorrow: &'static str,
    pub back_in: &'static str,
    pub back_tomorrow: &'static str,
    pub hours: &'static str,
    pub minutes: &'static str,

    pub loading: &'static str,
    pub select_group: &'static str,
    pub group: &'static str,
    pub today: &'static str,
    pub tomorrow: &'static str,
    pub updated: &'static str,
    pub not_published: &'static str,
    pub cannot_save: &'static str,

    pub tooltip: &'static str,
    pub no_group: &'static str,
    pub menu_open: &'static str,
    pub menu_settings: &'static str,
    pub menu_quit: &'static str,

    pub settings: &'static str,
    pub find_by_address: &'static str,
    pub change: &'static str,
    pub remove: &'static str,
    pub cancel: &'static str,
    pub try_again: &'static str,
    pub city_hint: &'static str,
    pub street_hint: &'static str,
    pub building_hint: &'static str,
    pub nothing_found: &'static str,
    pub not_in_schedule: &'static str,
    pub pick_your_group: &'static str,
    pub cannot_load_addresses: &'static str,
    pub follows_address: &'static str,
    pub outlined_group: &'static str,
    pub picked_by_hand: &'static str,
    pub group_changed: &'static str,
    pub group_changed_for: &'static str,
    pub still_showing: &'static str,
    pub no_group_now: &'static str,
    pub left_schedule: &'static str,
    pub in_group_now: &'static str,
    pub back_in_schedule: &'static str,
    pub out_of_schedule: &'static str,
    pub language: &'static str,
    pub accent_color: &'static str,
    pub default_color: &'static str,
    pub before_off: &'static str,
    pub before_on: &'static str,
    pub remind: (&'static str, &'static str),
    pub on_schedule_change: &'static str,
    pub my_group: &'static str,
    pub all_groups: &'static str,
    pub never: &'static str,
    pub notifications: &'static str,
    pub send_test: &'static str,
    pub sent: &'static str,
    pub failed: &'static str,
    pub updates: &'static str,
    pub check_every: (&'static str, &'static str),

    pub power_off_in: &'static str,
    pub power_on_in: &'static str,
    pub without_power: &'static str,
    pub at: &'static str,
    pub group_n: &'static str,
    pub was: &'static str,
    pub now: &'static str,
    pub more_without_power: &'static str,
    pub less_without_power: &'static str,
    pub changed_groups: &'static str,
    pub schedule_changed: &'static str,
    pub published: &'static str,
    pub on_today: &'static str,
    pub on_tomorrow: &'static str,
    pub all_day: &'static str,
}

/// Replaces each `{}` in `template` with the next of `args`.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut parts = template.split("{}");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (part, arg) in parts.zip(args.iter().chain(std::iter::repeat(&""))) {
        out.push_str(arg);
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests;
