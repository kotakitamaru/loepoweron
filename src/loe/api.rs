use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::schedule::{self, Schedule};

const TODAY_URL: &str = "https://api.loe.lviv.ua/api/menu_items/238";
const TOMORROW_URL: &str = "https://api.loe.lviv.ua/api/menu_items/256";
const MENU_URL: &str = "https://api.loe.lviv.ua/api/menus?page=1&type=photo-grafic";
const ARCHIVE_ITEM: &str = "Arhiv";

#[derive(Deserialize)]
struct Menus {
    #[serde(rename = "hydra:member")]
    members: Vec<Menu>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Menu {
    menu_items: Vec<MenuItem>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MenuItem {
    name: String,
    raw_html: Option<String>,
    #[serde(default)]
    children: Vec<MenuItem>,
}

pub struct Api {
    client: Client,
}

impl Api {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .build()?;
        Ok(Self { client })
    }

    /// Today's schedule followed by tomorrow's, skipping unpublished ones.
    pub fn fetch(&self) -> Result<Vec<Schedule>> {
        [TODAY_URL, TOMORROW_URL]
            .into_iter()
            .filter_map(|url| self.fetch_one(url).transpose())
            .collect()
    }

    /// All published schedule updates, oldest first (~2.4 MB download).
    pub fn fetch_archive(&self) -> Result<Vec<Schedule>> {
        let menus: Menus = self.get(MENU_URL)?;
        let archive = menus
            .members
            .into_iter()
            .flat_map(|m| m.menu_items)
            .find(|i| i.name == ARCHIVE_ITEM)
            .context("archive not found")?;
        let mut schedules = archive
            .children
            .iter()
            .filter_map(|i| schedule::parse(i.raw_html.as_deref().unwrap_or_default()).transpose())
            .collect::<Result<Vec<_>>>()?;
        schedules.sort_by_key(|s| s.updated_at);
        schedules.dedup();
        Ok(schedules)
    }

    fn fetch_one(&self, url: &str) -> Result<Option<Schedule>> {
        let item: MenuItem = self.get(url)?;
        schedule::parse(item.raw_html.as_deref().unwrap_or_default())
    }

    fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        Ok(self.client.get(url).send()?.error_for_status()?.json()?)
    }
}
