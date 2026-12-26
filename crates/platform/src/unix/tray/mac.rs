//! The Dock keeps the icon of a running app, and a click there brings it back.

use super::TrayEvent;

pub struct Tray;

impl Tray {
    /// Always there. The Dock never calls `chosen`.
    pub fn new(_name: &str, _chosen: impl Fn(TrayEvent) + Send + 'static) -> Option<Self> {
        Some(Self)
    }

    pub fn set_unread(&self, _unread: bool) {}
}
