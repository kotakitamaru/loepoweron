mod messages;
mod picture;

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::thread;

use zbus::blocking::{Connection, MessageIterator};
use zbus::zvariant::Value;
use zbus::{MatchRule, message};

pub use messages::{Notification, changes, group_changed, notice_text, reminder, samples};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// Desktop notifications over D-Bus.
pub struct Notifier {
    conn: Connection,
    sent: Arc<Mutex<HashSet<u32>>>,
}

impl Notifier {
    pub fn new() -> zbus::Result<Self> {
        Ok(Self {
            conn: Connection::session()?,
            sent: Arc::default(),
        })
    }

    pub fn send(&self, n: &Notification, accent: [u8; 3]) -> zbus::Result<()> {
        let actions = ["default", n.texts.menu_open];
        let mut hints: HashMap<&str, Value> = HashMap::new();
        hints.insert("desktop-entry", Value::from(env!("CARGO_PKG_NAME")));
        if let Some(image) = n.picture.as_ref().and_then(|p| picture::render(p, accent)) {
            let size = i32::try_from(image.size).unwrap_or_default();
            hints.insert(
                "image-data",
                Value::new((size, size, size * 4, true, 8, 4, image.rgba)),
            );
        }
        let reply = self.conn.call_method(
            Some(SERVICE),
            PATH,
            Some(SERVICE),
            "Notify",
            &(
                n.texts.app,
                0u32,
                env!("CARGO_PKG_NAME"),
                &n.summary,
                &n.body,
                &actions[..],
                hints,
                -1i32,
            ),
        )?;
        let id: u32 = reply.body().deserialize()?;
        if let Ok(mut sent) = self.sent.lock() {
            sent.insert(id);
        }
        Ok(())
    }

    /// Runs `f` on a background thread whenever one of our notifications is clicked.
    pub fn on_click(&self, f: impl Fn() + Send + 'static) -> zbus::Result<()> {
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .interface(SERVICE)?
            .member("ActionInvoked")?
            .build();
        let signals = MessageIterator::for_match_rule(rule, &self.conn, None)?;
        let sent = Arc::clone(&self.sent);
        thread::spawn(move || {
            for signal in signals.flatten() {
                let Ok((id, _action)) = signal.body().deserialize::<(u32, String)>() else {
                    continue;
                };
                if sent.lock().is_ok_and(|s| s.contains(&id)) {
                    f();
                }
            }
        });
        Ok(())
    }
}
