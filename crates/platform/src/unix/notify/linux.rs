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
    listener: Option<thread::JoinHandle<()>>,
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
        let listener = listen(bus.clone(), shown.clone());
        Some(Self {
            bus,
            shown,
            listener,
            name,
        })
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
        let retired = {
            let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
            remember(&mut shown, id, notice.clicked)
        };
        // Otherwise an evicted notification could keep showing mail after Barre locks.
        if let Some(id) = retired {
            self.close(id);
        }
    }

    fn close(&self, id: u32) {
        // Fails if the user closed it already.
        let _ = self.bus.call_method("CloseNotification", &(id,));
    }

    pub fn clear(&mut self) {
        let retired = {
            let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
            std::mem::take(&mut *shown)
        };
        for (id, _) in retired {
            self.close(id);
        }
    }
}

/// Keeps only active callbacks. A desktop may reuse an ID once it closes.
fn remember<T>(shown: &mut VecDeque<(u32, T)>, id: u32, callback: T) -> Option<u32> {
    shown.retain(|(old, _)| *old != id);
    shown.push_back((id, callback));
    if shown.len() > KEPT {
        shown.pop_front().map(|(old, _)| old)
    } else {
        None
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        // This is a dedicated connection. Closing it wakes the signal iterator
        // even if the notification service never sends another click.
        let _ = self.bus.connection().clone().close();
        if let Some(listener) = self.listener.take() {
            let _ = listener.join();
        }
    }
}

/// Hears of clicks until this notifier is dropped.
fn listen(bus: Proxy<'static>, shown: Shown) -> Option<thread::JoinHandle<()>> {
    let listening = thread::Builder::new().name("notify clicks".into());
    // Without it a click does nothing.
    listening
        .spawn(move || {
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
        })
        .ok()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_notice_is_either_retired_or_kept_for_clear() {
        let mut shown = VecDeque::new();
        let mut closed = Vec::new();
        for id in 1..=25 {
            closed.extend(remember(&mut shown, id, id));
        }
        assert_eq!(closed, [1, 2, 3, 4, 5]);
        // A reused desktop ID must map only to the new message.
        assert_eq!(remember(&mut shown, 8, 99), None);
        assert_eq!(shown.iter().find(|(id, _)| *id == 8), Some(&(8, 99)));
        closed.extend(shown.into_iter().map(|(id, _)| id));
        closed.sort_unstable();
        assert_eq!(closed, (1..=25).collect::<Vec<_>>());
    }
}
