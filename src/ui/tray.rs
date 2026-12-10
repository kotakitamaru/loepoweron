use std::collections::HashSet;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use chrono::Local;
use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};

use super::{AMBER, FAINT, describe};
use crate::config::Config;
use crate::i18n::{Lang, fill};
use crate::loe::api::Api;
use crate::loe::schedule::{self, Reminder, Schedule, Status};
use crate::notify::{self, Notification, Notifier};

const TICK: Duration = Duration::from_secs(60);
const ICON_SIZE: i32 = 32;
const RING_WIDTH: i32 = 5;

struct Tray {
    group: Option<String>,
    lang: Lang,
    schedules: Vec<Schedule>,
    popup: Option<Child>,
}

impl Tray {
    fn status(&self) -> Option<Status> {
        let group = self.group.as_deref()?;
        schedule::status(&self.schedules, group, Local::now().naive_local())
    }

    /// Closes the popup; returns whether it was open.
    fn close_popup(&mut self) -> bool {
        let Some(mut child) = self.popup.take() else {
            return false;
        };
        let open = matches!(child.try_wait(), Ok(None));
        if open {
            let _ = child.kill();
            let _ = child.wait();
        }
        open
    }

    fn toggle_popup(&mut self, click: Option<(i32, i32)>) {
        if !self.close_popup() {
            self.spawn_popup(click, false);
        }
    }

    fn open_popup(&mut self, settings: bool) {
        self.close_popup();
        self.spawn_popup(None, settings);
    }

    fn spawn_popup(&mut self, click: Option<(i32, i32)>, settings: bool) {
        let spawn = || {
            let mut command = Command::new(std::env::current_exe()?);
            command.arg("popup");
            if let Some((x, y)) = click {
                command.args(["--x", &x.to_string(), "--y", &y.to_string()]);
            }
            if settings {
                command.arg("--settings");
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
        self.lang.texts().app.into()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        vec![match self.status() {
            Some(Status::On { .. }) => circle(AMBER, false),
            Some(Status::Off { .. }) => circle(AMBER, true),
            None => circle(FAINT, false),
        }]
    }

    fn tool_tip(&self) -> ToolTip {
        let t = self.lang.texts();
        let (title, description) = match &self.group {
            None => (t.app.to_owned(), t.no_group.to_owned()),
            Some(g) => {
                let (headline, detail) = describe(self.status(), Local::now().naive_local(), t);
                (fill(t.tooltip, &[headline, g]), detail)
            }
        };
        ToolTip {
            title,
            description,
            ..Default::default()
        }
    }

    fn activate(&mut self, x: i32, y: i32) {
        let click = (x, y) != (0, 0);
        self.toggle_popup(click.then_some((x, y)));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let t = self.lang.texts();
        vec![
            StandardItem {
                label: t.menu_open.into(),
                activate: Box::new(|tray: &mut Self| tray.open_popup(false)),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: t.menu_settings.into(),
                activate: Box::new(|tray: &mut Self| tray.open_popup(true)),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: t.menu_quit.into(),
                activate: Box::new(|_| std::process::exit(0)),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn circle([r, g, b]: [u8; 3], hollow: bool) -> Icon {
    let radius = ICON_SIZE / 2;
    let inner = radius - RING_WIDTH;
    let data = (0..ICON_SIZE * ICON_SIZE)
        .flat_map(|i| {
            let (dx, dy) = (i % ICON_SIZE - radius, i / ICON_SIZE - radius);
            let d = dx * dx + dy * dy;
            let inside = d < radius * radius && !(hollow && d < inner * inner);
            [if inside { 0xff } else { 0 }, r, g, b]
        })
        .collect();
    Icon {
        width: ICON_SIZE,
        height: ICON_SIZE,
        data,
    }
}

pub fn run() -> Result<()> {
    let api = Api::new()?;
    let config = Config::load()?;
    let handle = Tray {
        group: config.group,
        lang: config.language,
        schedules: Vec::new(),
        popup: None,
    }
    .spawn()?;

    let notifier = Notifier::new()
        .inspect_err(|e| eprintln!("notifications unavailable: {e}"))
        .ok();

    if let Some(n) = &notifier {
        let handle = handle.clone();
        let _ = n
            .on_click(move || {
                handle.update(|tray| tray.open_popup(false));
            })
            .inspect_err(|e| eprintln!("notification clicks unavailable: {e}"));
    }
    let send = |n: Notification| {
        if let Some(notifier) = &notifier
            && let Err(e) = notifier.send(&n)
        {
            eprintln!("cannot notify: {e}");
        }
    };

    let mut schedules: Option<Vec<Schedule>> = None;
    let mut reminded = HashSet::new();
    let mut last_fetch: Option<Instant> = None;
    loop {
        let config = Config::load()
            .inspect_err(|e| eprintln!("cannot load config: {e:#}"))
            .unwrap_or_default();
        let now = Local::now().naive_local();

        if last_fetch.is_none_or(|t| t.elapsed() >= config.refresh_every()) {
            last_fetch = Some(Instant::now());
            match api.fetch() {
                Ok(new) => {
                    if let Some(old) = &schedules {
                        let changes = schedule::changes(old, &new);
                        let group = config.group.as_deref();
                        let t = config.language.texts();
                        for n in
                            notify::changes(&changes, config.notify_changes, group, now.date(), t)
                        {
                            send(n);
                        }
                    }
                    schedules = Some(new);
                }
                Err(e) => eprintln!("fetch failed: {e:#}"),
            }
        }

        if let (Some(s), Some(group)) = (&schedules, &config.group) {
            for r in schedule::reminders(s, group, now, config.remind_lead()) {
                let wanted = match r {
                    Reminder::Off(_) => config.remind_before_off,
                    Reminder::On(_) => config.remind_before_on,
                };
                if wanted && reminded.insert(r) {
                    send(notify::reminder(r, group, now, config.language.texts()));
                }
            }
            reminded.retain(|r: &Reminder| r.at() > now);
        }

        let current = schedules.clone();
        handle.update(|tray| {
            tray.group = config.group;
            tray.lang = config.language;
            if let Some(s) = current {
                tray.schedules = s;
            }
        });
        thread::sleep(TICK);
    }
}
