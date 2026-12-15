use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::blocking::Client;
use reqwest::header::ACCEPT;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::address::{self, Account, Building, City, Place, Street};
use super::schedule::{self, Schedule};

const TODAY_URL: &str = "https://api.loe.lviv.ua/api/menu_items/238";
const TOMORROW_URL: &str = "https://api.loe.lviv.ua/api/menu_items/256";
const MENU_URL: &str = "https://api.loe.lviv.ua/api/menus?page=1&type=photo-grafic";
const ARCHIVE_ITEM: &str = "Arhiv";
/// Address lookup; rate-limited, answers 429 to a few quick requests in a row.
const ADDRESS_API: &str = "https://power-api.loe.lviv.ua/api";

/// The address API answers a plain array or, for some endpoints, a JSON-LD collection.
#[derive(Deserialize)]
#[serde(untagged)]
enum List<T> {
    Plain(Vec<T>),
    Collection {
        #[serde(rename = "hydra:member")]
        members: Vec<T>,
    },
}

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

    /// All cities and villages LOE serves (~2000, ~30 KB).
    pub fn cities(&self) -> Result<Vec<Place>> {
        let cities: Vec<City> = self.get_list("pw_cities?pagination=false")?;
        Ok(by_name(cities.into_iter().map(Place::from).collect()))
    }

    pub fn streets(&self, city: u32) -> Result<Vec<Place>> {
        let streets: Vec<Street> =
            self.get_list(&format!("pw_streets?pagination=false&city.id={city}"))?;
        Ok(by_name(streets.into_iter().map(Place::from).collect()))
    }

    /// The street's buildings with their groups; one entry per flat is fetched (up to ~1 MB).
    pub fn buildings(&self, city: u32, street: u32) -> Result<Vec<Building>> {
        let accounts: Vec<Account> = self.get_list(&format!(
            "pw_accounts?pagination=false&city.id={city}&street.id={street}"
        ))?;
        Ok(address::buildings(accounts))
    }

    fn get_list<T: DeserializeOwned>(&self, path: &str) -> Result<Vec<T>> {
        let url = format!("{ADDRESS_API}/{path}");
        let response = self
            .client
            .get(&url)
            .header(ACCEPT, "application/json")
            .send()?;
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            anyhow::bail!("too many requests, try again in a minute");
        }
        Ok(match response.error_for_status()?.json()? {
            List::Plain(items) | List::Collection { members: items } => items,
        })
    }

    fn fetch_one(&self, url: &str) -> Result<Option<Schedule>> {
        let item: MenuItem = self.get(url)?;
        schedule::parse(item.raw_html.as_deref().unwrap_or_default())
    }

    fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        Ok(self.client.get(url).send()?.error_for_status()?.json()?)
    }
}

fn by_name(mut places: Vec<Place>) -> Vec<Place> {
    places.sort_by(|a, b| a.name.cmp(&b.name));
    places
}

#[cfg(test)]
mod tests;
