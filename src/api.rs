use std::time::Duration;

use anyhow::Result;
use reqwest::blocking::Client;
use serde::Deserialize;

use crate::schedule::{self, Schedule};

const TODAY_URL: &str = "https://api.loe.lviv.ua/api/menu_items/238";
const TOMORROW_URL: &str = "https://api.loe.lviv.ua/api/menu_items/256";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MenuItem {
    raw_html: Option<String>,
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

    fn fetch_one(&self, url: &str) -> Result<Option<Schedule>> {
        let item: MenuItem = self.client.get(url).send()?.error_for_status()?.json()?;
        schedule::parse(item.raw_html.as_deref().unwrap_or_default())
    }
}
