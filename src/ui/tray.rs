use std::collections::HashSet;
use std::fs::{self, File, TryLockError};
use std::path::PathBuf;
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use chrono::{Local, NaiveDate, NaiveDateTime};
use directories::ProjectDirs;
use ksni::blocking::TrayMethods;
use ksni::menu::StandardItem;
use ksni::{Icon, MenuItem, ToolTip};

use super::{FAINT, accent, describe};
use crate::config::Config;
use crate::i18n::{Lang, fill};
use crate::loe::api::Api;
use crate::loe::schedule::{self, Reminder, Schedule, Status};
use crate::notify::{self, Notification, Notifier};

const TICK: Duration = Duration::from_secs(1);
const ADDRESS_RETRY: Duration = Duration::from_hours(1);
const ICON_SIZE: i32 = 32;
const RING_WIDTH: i32 = 5;

struct Tray {
    group: Option<String>,
    lang: Lang,
    accent: [u8; 3],
    schedules: Vec<Schedule>,
    popup: Option<Child>,
    /// Where the icon was last clicked; used to place popups opened from the menu.
    icon_at: Option<(i32, i32)>,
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
        self.spawn_popup(self.icon_at, settings);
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
            Some(Status::On { .. }) => circle(self.accent, false),
            Some(Status::Off { .. }) => circle(self.accent, true),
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
        if (x, y) != (0, 0) && self.icon_at != Some((x, y)) {
            self.icon_at = Some((x, y));
            save_icon_position((x, y));
        }
        self.toggle_popup(self.icon_at);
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

/// Looks up the address's group once a day, retrying hourly on failure, and saves what was
/// found; returns a notification if the group moved.
fn check_address(
    api: &Api,
    config: &mut Config,
    today: NaiveDate,
    tried: &mut Option<Instant>,
) -> Option<Notification> {
    let a = config.address.as_ref().filter(|a| a.checked < today)?;
    if tried.is_some_and(|t| t.elapsed() < ADDRESS_RETRY) {
        return None;
    }
    *tried = Some(Instant::now());
    let buildings = api
        .buildings(a.city_id, a.street_id)
        .inspect_err(|e| eprintln!("address check failed: {e:#}"))
        .ok()?;
    let groups = buildings
        .into_iter()
        .find(|b| b.name == a.building)
        .map_or_else(Vec::new, |b| b.groups);
    let notice = config.recheck_address(&groups, today);
    if let Err(e) = config.save() {
        eprintln!("cannot save config: {e:#}");
    }
    let t = config.language.texts();
    notice.map(|n| notify::group_changed(&n, config.group.as_deref(), t))
}

/// Reminders that are due now and weren't sent yet; forgets those already past.
fn due_reminders(
    config: &Config,
    schedules: &[Schedule],
    now: NaiveDateTime,
    reminded: &mut HashSet<Reminder>,
) -> Vec<Notification> {
    let Some(group) = &config.group else {
        return Vec::new();
    };
    let due = schedule::reminders(schedules, group, now, config.remind_lead())
        .into_iter()
        .filter(|r| match r {
            Reminder::Off(_) => config.remind_before_off,
            Reminder::On(_) => config.remind_before_on,
        })
        .filter(|r| reminded.insert(*r))
        .map(|r| notify::reminder(r, group, now, config.language.texts()))
        .collect();
    reminded.retain(|r| r.at() > now);
    due
}

fn dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("", "", env!("CARGO_PKG_NAME")).context("cannot determine home directory")
}

fn icon_position_file() -> Result<PathBuf> {
    Ok(dirs()?.cache_dir().join("icon-position"))
}

/// The last known icon position, kept across restarts; written as "x y".
fn load_icon_position() -> Option<(i32, i32)> {
    let text = fs::read_to_string(icon_position_file().ok()?).ok()?;
    let (x, y) = text.trim().split_once(' ')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn save_icon_position((x, y): (i32, i32)) {
    let save = || -> Result<()> {
        let file = icon_position_file()?;
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        Ok(fs::write(file, format!("{x} {y}"))?)
    };
    if let Err(e) = save() {
        eprintln!("cannot save icon position: {e:#}");
    }
}

/// Holds a lock for as long as the tray runs; `None` when another tray already holds it.
fn single_instance() -> Result<Option<File>> {
    let dirs = dirs()?;
    let dir = dirs.runtime_dir().unwrap_or(dirs.cache_dir());
    fs::create_dir_all(dir)?;
    let file = File::create(dir.join("tray.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

/// Runs the tray; if it is already running, opens the popup instead.
pub fn run() -> Result<()> {
    let Some(_lock) = single_instance()? else {
        #[allow(clippy::cast_precision_loss)]
        let at = load_icon_position().map(|(x, y)| iced::Point::new(x as f32, y as f32));
        return super::popup::run(at, false);
    };
    let api = Api::new()?;
    let config = Config::load()?;
    let handle = Tray {
        group: config.group.clone(),
        lang: config.language,
        accent: accent(&config),
        schedules: Vec::new(),
        popup: None,
        icon_at: load_icon_position(),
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
    let send = |n: Notification, accent: [u8; 3]| {
        if let Some(notifier) = &notifier
            && let Err(e) = notifier.send(&n, accent)
        {
            eprintln!("cannot notify: {e}");
        }
    };

    let mut schedules: Option<Vec<Schedule>> = None;
    let mut reminded = HashSet::new();
    let mut last_fetch: Option<Instant> = None;
    let mut config_changed_at = Config::modified();
    let mut config = config;
    let mut minute = None;
    let mut address_tried: Option<Instant> = None;
    loop {
        let mut dirty = false;
        let modified = Config::modified();
        if modified != config_changed_at {
            config_changed_at = modified;
            config = Config::load()
                .inspect_err(|e| eprintln!("cannot load config: {e:#}"))
                .unwrap_or_default();
            dirty = true;
        }
        let now = Local::now().naive_local();
        let this_minute = now.format("%F %H:%M").to_string();
        if minute.as_ref() != Some(&this_minute) {
            minute = Some(this_minute);
            dirty = true;
        }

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
                            send(n, accent(&config));
                        }
                    }
                    schedules = Some(new);
                    dirty = true;
                }
                Err(e) => eprintln!("fetch failed: {e:#}"),
            }
        }

        // The saved config is picked up on the next tick like any other change.
        if let Some(n) = check_address(&api, &mut config, now.date(), &mut address_tried) {
            send(n, accent(&config));
        }

        if dirty {
            if let Some(s) = &schedules {
                for n in due_reminders(&config, s, now, &mut reminded) {
                    send(n, accent(&config));
                }
            }

            let (group, lang, current) = (config.group.clone(), config.language, schedules.clone());
            let color = accent(&config);
            handle.update(|tray| {
                tray.group = group;
                tray.lang = lang;
                tray.accent = color;
                if let Some(s) = current {
                    tray.schedules = s;
                }
            });
        }
        thread::sleep(TICK);
    }
}
