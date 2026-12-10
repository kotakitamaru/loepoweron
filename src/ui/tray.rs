use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::Local;
use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};

use super::{GREEN, RED};
use crate::config::Config;
use crate::loe::api::Api;
use crate::loe::schedule::{self, Schedule};

const TICK: Duration = Duration::from_secs(60);
const ICON_SIZE: i32 = 32;
const GRAY: [u8; 3] = [0x90, 0x90, 0x90];

struct Tray {
    group: Option<String>,
    schedules: Vec<Schedule>,
    popup: Option<Child>,
}

impl Tray {
    fn today(&self) -> Option<&Schedule> {
        let today = Local::now().date_naive();
        self.schedules.iter().find(|s| s.date == today)
    }

    fn toggle_popup(&mut self, click: Option<(i32, i32)>) {
        if let Some(mut child) = self.popup.take()
            && matches!(child.try_wait(), Ok(None))
        {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        let spawn = || {
            let mut command = Command::new(std::env::current_exe()?);
            command.arg("popup");
            if let Some((x, y)) = click {
                command.args(["--x", &x.to_string(), "--y", &y.to_string()]);
            }
            command.spawn()
        };
        self.popup = spawn()
            .inspect_err(|e| eprintln!("cannot open popup: {e}"))
            .ok();
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        env!("CARGO_PKG_NAME").into()
    }

    fn title(&self) -> String {
        "Power outages".into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let now = Local::now().time();
        let color = match (&self.group, self.today()) {
            (Some(g), Some(s)) if s.is_off(g, now) => RED,
            (Some(_), Some(_)) => GREEN,
            _ => GRAY,
        };
        vec![circle(color)]
    }

    fn tool_tip(&self) -> ToolTip {
        let description = match (&self.group, self.today()) {
            (None, _) => "No group selected".to_owned(),
            (Some(_), None) => "No schedule for today".to_owned(),
            (Some(g), Some(s)) => s.groups.get(g).map_or_else(
                || format!("Group {g} not in schedule"),
                |o| format!("Group {g}: {}", schedule::describe(o)),
            ),
        };
        ToolTip {
            title: "Power outages".into(),
            description,
            ..Default::default()
        }
    }

    fn activate(&mut self, x: i32, y: i32) {
        let click = (x, y) != (0, 0);
        self.toggle_popup(click.then_some((x, y)));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Open".into(),
                activate: Box::new(|tray: &mut Self| tray.toggle_popup(None)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn circle([r, g, b]: [u8; 3]) -> Icon {
    let radius = ICON_SIZE / 2;
    let data = (0..ICON_SIZE * ICON_SIZE)
        .flat_map(|i| {
            let (dx, dy) = (i % ICON_SIZE - radius, i / ICON_SIZE - radius);
            let alpha = if dx * dx + dy * dy < radius * radius {
                0xff
            } else {
                0
            };
            [alpha, r, g, b]
        })
        .collect();
    Icon {
        width: ICON_SIZE,
        height: ICON_SIZE,
        data,
    }
}

pub fn run(poll_every: Duration) -> Result<()> {
    let api = Api::new()?;
    let handle = Tray {
        group: Config::load()?.group,
        schedules: Vec::new(),
        popup: None,
    }
    .spawn()?;

    let mut last_fetch: Option<Instant> = None;
    loop {
        let schedules = if last_fetch.is_none_or(|t| t.elapsed() >= poll_every) {
            last_fetch = Some(Instant::now());
            api.fetch()
                .inspect_err(|e| eprintln!("fetch failed: {e:#}"))
                .ok()
        } else {
            None
        };
        let group = Config::load()
            .inspect_err(|e| eprintln!("cannot load config: {e:#}"))
            .ok()
            .and_then(|c| c.group);

        handle.update(|tray| {
            tray.group = group;
            if let Some(s) = schedules {
                tray.schedules = s;
            }
        });
        thread::sleep(TICK);
    }
}
