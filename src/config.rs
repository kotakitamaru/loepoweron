use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use chrono::TimeDelta;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub group: Option<String>,
    pub language: Lang,
    /// Hex colour like "#f4b740"; `None` for the default.
    pub accent: Option<String>,
    pub remind_before_off: bool,
    pub remind_before_on: bool,
    pub remind_minutes: u32,
    pub notify_changes: ChangeScope,
    pub refresh_minutes: u32,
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
