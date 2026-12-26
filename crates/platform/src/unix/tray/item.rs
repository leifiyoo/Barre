//! What the panel asks about the icon.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use zbus::interface;
use zbus::zvariant::ObjectPath;

use super::{Chosen, TrayEvent, menu, picture};

/// Width, height, then alpha, red, green and blue per pixel.
type Pixmap = (i32, i32, Vec<u8>);

pub struct Item {
    name: String,
    unread: Arc<AtomicBool>,
    chosen: Chosen,
}

impl Item {
    pub fn new(name: String, unread: Arc<AtomicBool>, chosen: Chosen) -> Self {
        Self {
            name,
            unread,
            chosen,
        }
    }
}

#[interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    fn activate(&self, _x: i32, _y: i32) {
        (self.chosen)(TrayEvent::Open);
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        (self.chosen)(TrayEvent::Open);
    }

    #[zbus(property)]
    fn category(&self) -> &str {
        "Communications"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "barre"
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        &self.name
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<Pixmap> {
        picture::pictures(self.unread.load(Ordering::Relaxed))
    }

    #[zbus(property)]
    fn tool_tip(&self) -> (&str, Vec<Pixmap>, &str, &str) {
        ("", Vec::new(), &self.name, "")
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn menu(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked(menu::PATH)
    }
}
