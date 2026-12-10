use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::schedule::Schedule;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    pub group: Option<String>,
}

pub struct Store {
    config_path: PathBuf,
    history_path: PathBuf,
}

impl Store {
    pub fn new() -> Result<Self> {
        let dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME"))
            .context("cannot determine home directory")?;
        Ok(Self {
            config_path: dirs.config_dir().join("config.toml"),
            history_path: dirs.data_dir().join("history.jsonl"),
        })
    }

    pub fn load_config(&self) -> Result<Config> {
        match fs::read_to_string(&self.config_path) {
            Ok(s) => Ok(toml::from_str(&s)?),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save_config(&self, config: &Config) -> Result<()> {
        create_parent_dir(&self.config_path)?;
        Ok(fs::write(&self.config_path, toml::to_string(config)?)?)
    }

    pub fn history(&self) -> Result<Vec<Schedule>> {
        let file = match fs::File::open(&self.history_path) {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        BufReader::new(file)
            .lines()
            .map(|line| Ok(serde_json::from_str(&line?)?))
            .collect()
    }

    /// Appends schedules not seen before; returns the newly added ones.
    pub fn record(&self, schedules: Vec<Schedule>) -> Result<Vec<Schedule>> {
        let history = self.history()?;
        let new: Vec<_> = schedules
            .into_iter()
            .filter(|s| !history.contains(s))
            .collect();
        if new.is_empty() {
            return Ok(new);
        }

        create_parent_dir(&self.history_path)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.history_path)?;
        for s in &new {
            writeln!(file, "{}", serde_json::to_string(s)?)?;
        }
        Ok(new)
    }
}

fn create_parent_dir(path: &Path) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    Ok(())
}
