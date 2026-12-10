mod config;
mod i18n;
mod loe;
mod notify;
mod ui;

use std::thread;
use std::time::Duration;

use anyhow::{Result, bail};
use chrono::Local;
use clap::{Parser, Subcommand};

use config::Config;
use loe::api::Api;
use loe::schedule::{self, Schedule};
use ui::{popup, tray};

#[derive(Parser)]
#[command(about = "Lviv (LOE) power outage schedule")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Show today's and tomorrow's schedule
    Show {
        /// Group to show instead of the saved one
        #[arg(short, long)]
        group: Option<String>,
        /// Show all groups
        #[arg(short, long)]
        all: bool,
    },
    /// Remember a group, e.g. 1.2
    SetGroup { group: String },
    /// Poll for updates and print changes
    Watch {
        #[arg(short, long, default_value_t = 5)]
        minutes: u64,
    },
    /// Run the tray icon
    Tray,
    /// Open the schedule popup, placed near the given screen point
    Popup {
        #[arg(long, requires = "y")]
        x: Option<f32>,
        #[arg(long, requires = "x")]
        y: Option<f32>,
        /// Open the settings instead of the schedule
        #[arg(long)]
        settings: bool,
    },
    /// Show past schedule updates from the site's archive
    History {
        #[arg(short, long)]
        group: Option<String>,
        /// Number of latest updates to show
        #[arg(short = 'n', long, default_value_t = 10)]
        count: usize,
    },
}

fn main() -> Result<()> {
    let saved_group = Config::load()?.group;

    match Cli::parse().command.unwrap_or(Command::Show {
        group: None,
        all: false,
    }) {
        Command::Show { group, all } => {
            let group = if all { None } else { group.or(saved_group) };
            for s in &Api::new()?.fetch()? {
                print(s, group.as_deref());
            }
        }
        Command::SetGroup { group } => {
            if !schedule::is_valid_group(&group) {
                bail!("group must look like 1.2");
            }
            Config {
                group: Some(group),
                ..Config::load()?
            }
            .save()?;
        }
        Command::Watch { minutes } => {
            let api = Api::new()?;
            let mut last = Vec::new();
            loop {
                match api.fetch() {
                    Ok(schedules) => {
                        for s in schedules.iter().filter(|s| !last.contains(*s)) {
                            print(s, saved_group.as_deref());
                        }
                        last = schedules;
                    }
                    Err(e) => eprintln!("{}: {e:#}", Local::now().format("%H:%M")),
                }
                thread::sleep(Duration::from_secs(minutes * 60));
            }
        }
        Command::Tray => tray::run()?,
        Command::Popup { x, y, settings } => {
            popup::run(x.zip(y).map(|(x, y)| iced::Point::new(x, y)), settings)?;
        }
        Command::History { group, count } => {
            let group = group.or(saved_group);
            let archive = Api::new()?.fetch_archive()?;
            for s in &archive[archive.len().saturating_sub(count)..] {
                print(s, group.as_deref());
            }
        }
    }
    Ok(())
}

fn print(schedule: &Schedule, group: Option<&str>) {
    println!(
        "{} (updated {})",
        schedule.date.format("%d.%m.%Y"),
        schedule.updated_at.format("%H:%M %d.%m")
    );
    for (name, outages) in &schedule.groups {
        if group.is_some_and(|g| g != name) {
            continue;
        }
        println!("  {name}: {}", schedule::describe(outages));
    }
}
