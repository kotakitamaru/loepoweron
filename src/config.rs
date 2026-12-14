use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use chrono::{NaiveDate, TimeDelta};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::loe::address;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub group: Option<String>,
    /// Where the user lives; its group is re-checked daily.
    pub address: Option<Address>,
    /// A group change the daily check found; shown in the popup until dismissed.
    pub group_notice: Option<GroupNotice>,
    pub language: Lang,
    /// Hex colour like "#f4b740"; `None` for the default.
    pub accent: Option<String>,
    pub remind_before_off: bool,
    pub remind_before_on: bool,
    pub remind_minutes: u32,
    pub notify_changes: ChangeScope,
    pub refresh_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub city_id: u32,
    pub city: String,
    pub street_id: u32,
    pub street: String,
    pub building: String,
    /// The building's group; `Config::group` follows it unless picked by hand.
    /// `None` while the building is outside the hourly schedule.
    pub group: Option<String>,
    pub checked: NaiveDate,
}

impl Address {
    pub fn label(&self) -> String {
        format!("{}, {}, {}", self.street, self.building, self.city)
    }
}

/// The address's group changed; `None` on either side means outside the hourly schedule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupNotice {
    pub address: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangeScope {
    #[default]
    MyGroup,
    All,
    Off,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            group: None,
            address: None,
            group_notice: None,
            language: Lang::default(),
            accent: None,
            remind_before_off: true,
            remind_before_on: true,
            remind_minutes: 15,
            notify_changes: ChangeScope::default(),
            refresh_minutes: 5,
        }
    }
}

impl Config {
    /// Whether the group comes from the address rather than a pick by hand.
    pub fn follows_address(&self) -> bool {
        self.address
            .as_ref()
            .is_some_and(|a| a.group.is_some() && self.group == a.group)
    }

    /// Records the address's groups as found today. If its group changed, a notice is kept
    /// for the popup and the group follows it, unless picked by hand. Outside the schedule
    /// the shown group stays, and returns with the address's next group.
    pub fn recheck_address(&mut self, groups: &[String], today: NaiveDate) -> Option<GroupNotice> {
        let following = self
            .address
            .as_ref()
            .is_some_and(|a| a.group.is_none() || self.group == a.group);
        let a = self.address.as_mut()?;
        a.checked = today;
        let now = address::regroup(a.group.as_deref(), groups).map(str::to_owned);
        if now == a.group {
            return None;
        }
        let notice = GroupNotice {
            address: a.label(),
            from: std::mem::replace(&mut a.group, now.clone()),
            to: now.clone(),
        };
        if following && now.is_some() {
            self.group = now;
        }
        self.group_notice = Some(notice.clone());
        Some(notice)
    }

    pub fn remind_lead(&self) -> TimeDelta {
        TimeDelta::minutes(self.remind_minutes.clamp(1, 240).into())
    }

    pub fn refresh_every(&self) -> Duration {
        Duration::from_secs(u64::from(self.refresh_minutes.clamp(1, 60)) * 60)
    }

    pub fn load() -> Result<Self> {
        match fs::read_to_string(path()?) {
            Ok(s) => Ok(toml::from_str(&s)?),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// When the config file was last written; `None` if it doesn't exist.
    pub fn modified() -> Option<SystemTime> {
        fs::metadata(path().ok()?).and_then(|m| m.modified()).ok()
    }

    pub fn save(&self) -> Result<()> {
        let path = path()?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        Ok(fs::write(path, toml::to_string(self)?)?)
    }
}

fn path() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
        .context("cannot determine home directory")?;
    Ok(dirs.config_dir().join("config.toml"))
}

#[cfg(test)]
mod tests;
