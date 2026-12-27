use barre_i18n::t;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::Value;

use super::{Clicked, Notice};

/// Clicks are heard of for this many of the newest.
const KEPT: usize = 20;

type Shown = Arc<Mutex<VecDeque<(u32, Clicked)>>>;

pub struct Desk {
    bus: Proxy<'static>,
    shown: Shown,
    name: String,
}

impl Desk {
    pub fn open(name: String) -> Option<Self> {
        let connection = Connection::session().ok()?;
        let bus = Proxy::new(
            &connection,
            "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications",
            "org.freedesktop.Notifications",
        )
        .ok()?;
        let shown = Shown::default();
        listen(bus.clone(), shown.clone());
        Some(Self { bus, shown, name })
    }

    /// Linux asks nobody.
    pub fn ask(&mut self) {}

    pub fn show(&mut self, notice: Notice) {
        let lines = [&notice.text, &notice.detail];
        let lines = lines.into_iter().filter(|line| !line.is_empty());
        // Many desktops read the text as markup.
        let body: Vec<String> = lines.map(|line| escape(line)).collect();
        // "default" is the click on the notification itself.
        let mut actions = vec!["default", t("Open")];
        for (label, argument) in notice.buttons {
            actions.extend([*argument, t(label)]);
        }
        let mut hints = HashMap::new();
        hints.insert("desktop-entry", Value::from("barre"));
        hints.insert("suppress-sound", Value::from(!notice.sound));
        let message = (
            self.name.as_str(),
            0_u32,
            "barre",
            notice.title.as_str(),
            body.join("\n"),
            actions,
            hints,
            -1_i32,
        );
        let Ok(id) = self.bus.call::<_, _, u32>("Notify", &message) else {
            return;
        };
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        shown.push_back((id, notice.clicked));
        if shown.len() > KEPT {
            shown.pop_front();
        }
    }

    pub fn clear(&mut self) {
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        for (id, _) in shown.drain(..) {
            // Fails if the user closed it already.
            let _ = self.bus.call_method("CloseNotification", &(id,));
        }
    }
}

/// Hears of clicks until the bus ends, which is when Barre ends.
fn listen(bus: Proxy<'static>, shown: Shown) {
    let listening = thread::Builder::new().name("notify clicks".into());
    // Without it a click does nothing.
    let _ = listening.spawn(move || {
        let Ok(clicks) = bus.receive_signal("ActionInvoked") else {
            return;
        };
        for click in clicks {
            let Ok((id, action)) = click.body().deserialize::<(u32, String)>() else {
                continue;
            };
            let shown = shown.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, clicked)) = shown.iter().find(|(shown, _)| *shown == id) {
                clicked(if action == "default" { "" } else { &action });
            }
        }
    });
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
