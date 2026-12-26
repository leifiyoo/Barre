//! Against a panel of our own. Needs a session bus and none that has a panel:
//! `dbus-run-session cargo test -p barre-platform tray`.

use std::sync::mpsc;

use zbus::blocking::{Connection, Proxy, connection};
use zbus::interface;
use zbus::zvariant::{OwnedValue, Value};

use super::*;

struct Panel(mpsc::Sender<String>);

#[interface(name = "org.kde.StatusNotifierWatcher")]
impl Panel {
    fn register_status_notifier_item(&self, name: String) {
        let _ = self.0.send(name);
    }

    #[zbus(property)]
    fn is_status_notifier_host_registered(&self) -> bool {
        true
    }
}

#[test]
fn a_panel_gets_the_icon_and_its_menu() {
    let (said, heard) = mpsc::channel();
    let panel = connection::Builder::session()
        .and_then(|bus| bus.name(WATCHER))
        .and_then(|bus| bus.serve_at("/StatusNotifierWatcher", Panel(said)))
        .and_then(|bus| bus.build());
    // No bus here, or a desktop with a panel of its own.
    let Ok(_panel) = panel else {
        return;
    };
    let (chosen, choices) = mpsc::channel();
    let tray = Tray::new("Barre", move |event| {
        let _ = chosen.send(event);
    });
    let tray = tray.expect("no icon");
    let item = heard.recv_timeout(Duration::from_secs(2)).unwrap();

    let bus = Connection::session().unwrap();
    let icon = Proxy::new(&bus, item.clone(), ITEM, "org.kde.StatusNotifierItem").unwrap();
    let pictures: Vec<(i32, i32, Vec<u8>)> = icon.get_property("IconPixmap").unwrap();
    assert_eq!(pictures.len(), 3);
    let _: () = icon.call("Activate", &(0, 0)).unwrap();

    let entries = Proxy::new(&bus, item, menu::PATH, "com.canonical.dbusmenu").unwrap();
    type Layout = (
        i32,
        std::collections::HashMap<String, OwnedValue>,
        Vec<OwnedValue>,
    );
    let (_, (_, _, children)): (u32, Layout) = entries
        .call("GetLayout", &(0, -1, Vec::<String>::new()))
        .unwrap();
    assert_eq!(children.len(), 2);
    let _: () = entries
        .call("Event", &(2, "clicked", Value::from(0), 0_u32))
        .unwrap();

    let second = Duration::from_secs(2);
    assert_eq!(choices.recv_timeout(second), Ok(TrayEvent::Open));
    assert_eq!(choices.recv_timeout(second), Ok(TrayEvent::Quit));
    drop(tray);
}
