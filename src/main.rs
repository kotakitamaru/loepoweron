mod api;
mod schedule;
mod store;

use std::thread;
use std::time::Duration;

use anyhow::{Result, bail};
use chrono::Local;
use clap::{Parser, Subcommand};

use api::Api;
use schedule::Schedule;
use store::Store;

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
    /// Poll for updates and record them to history
    Watch {
        #[arg(short, long, default_value_t = 5)]
        minutes: u64,
    },
    /// Show recorded schedule updates
    History {
        #[arg(short, long)]
        group: Option<String>,
    },
}

fn main() -> Result<()> {
    let store = Store::new()?;
    let saved_group = store.load_config()?.group;

    match Cli::parse().command.unwrap_or(Command::Show {
        group: None,
        all: false,
    }) {
        Command::Show { group, all } => {
            let group = if all { None } else { group.or(saved_group) };
            let schedules = Api::new()?.fetch()?;
            store.record(schedules.clone())?;
            for s in &schedules {
                print(s, group.as_deref());
            }
        }
        Command::SetGroup { group } => {
            if !schedule::is_valid_group(&group) {
                bail!("group must look like 1.2");
            }
            store.save_config(&store::Config { group: Some(group) })?;
        }
        Command::Watch { minutes } => {
            let api = Api::new()?;
            loop {
                match api.fetch().and_then(|s| store.record(s)) {
                    Ok(new) => new.iter().for_each(|s| print(s, saved_group.as_deref())),
                    Err(e) => eprintln!("{}: {e:#}", Local::now().format("%H:%M")),
                }
                thread::sleep(Duration::from_secs(minutes * 60));
            }
        }
        Command::History { group } => {
            let group = group.or(saved_group);
            for s in &store.history()? {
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
        let text = if outages.is_empty() {
            "power on".to_owned()
        } else {
            outages
                .iter()
                .map(|o| format!("{}–{}", o.from, o.to))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!("  {name}: {text}");
    }
}
