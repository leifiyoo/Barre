//! A StatusNotifierItem with a menu, which KDE, Ubuntu and most panels show.
//! Desktops without it, such as GNOME without the extension, get no icon.

mod item;
mod menu;
mod picture;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use zbus::blocking::fdo::DBusProxy;
use zbus::blocking::{Connection, Proxy, connection};

use super::TrayEvent;

const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const ITEM: &str = "/StatusNotifierItem";

type Chosen = Arc<dyn Fn(TrayEvent) + Send + Sync>;

/// Shows the icon until it is dropped.
pub struct Tray {
    connection: Connection,
    unread: Arc<AtomicBool>,
}

impl Tray {
    /// `None` if no panel takes icons.
    pub fn new(name: &str, chosen: impl Fn(TrayEvent) + Send + 'static) -> Option<Self> {
        let chosen = std::sync::Mutex::new(chosen);
        let chosen: Chosen = Arc::new(move |event| {
            if let Ok(chosen) = chosen.lock() {
                chosen(event);
            }
        });
        let name = name.to_owned();
        let (made, taken) = mpsc::channel();
        // A panel that does not answer must not hold up the window.
        thread::Builder::new()
            .name("tray".into())
            .spawn(move || {
                let _ = made.send(show(name, chosen).ok());
            })
            .ok()?;
        taken.recv_timeout(Duration::from_secs(2)).ok()?
    }

    /// Puts a dot on the icon, or takes it away.
    pub fn set_unread(&self, unread: bool) {
        if self.unread.swap(unread, Ordering::Relaxed) != unread {
            // Fails only when the bus is gone, and the icon with it.
            let _ = self.connection.emit_signal(
                None::<&str>,
                ITEM,
                "org.kde.StatusNotifierItem",
                "NewIcon",
                &(),
            );
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // The panel takes the icon away when the connection ends.
        let _ = self.connection.clone().close();
    }
}

fn show(name: String, chosen: Chosen) -> zbus::Result<Tray> {
    let unread = Arc::new(AtomicBool::new(false));
    let item = item::Item::new(name, unread.clone(), chosen.clone());
    let connection = connection::Builder::session()?
        .serve_at(ITEM, item)?
        .serve_at(menu::PATH, menu::Menu::new(chosen))?
        .build()?;
    let watcher = Proxy::new(&connection, WATCHER, "/StatusNotifierWatcher", WATCHER)?;
    if !watcher.get_property::<bool>("IsStatusNotifierHostRegistered")? {
        return Err(zbus::Error::Failure("no panel".into()));
    }
    register(&connection)?;
    come_back(connection.clone())?;
    Ok(Tray { connection, unread })
}

fn register(connection: &Connection) -> zbus::Result<()> {
    let own = connection.unique_name().map(|name| name.to_string());
    connection.call_method(
        Some(WATCHER),
        "/StatusNotifierWatcher",
        Some(WATCHER),
        "RegisterStatusNotifierItem",
        &own.unwrap_or_default(),
    )?;
    Ok(())
}

/// A panel that starts anew, as after some screen locks, forgot the icon.
fn come_back(connection: Connection) -> zbus::Result<()> {
    let bus = DBusProxy::new(&connection)?;
    let changes = bus.receive_name_owner_changed_with_args(&[(0, WATCHER)])?;
    thread::Builder::new()
        .name("tray-panel".into())
        .spawn(move || {
            // Ends when the connection closes.
            for change in changes {
                let started = change.args().is_ok_and(|args| args.new_owner.is_some());
                if started && register(&connection).is_err() {
                    break;
                }
            }
        })
        .map_err(|error| zbus::Error::Failure(error.to_string()))?;
    Ok(())
}
