//! There is no icon in the panel or the menu bar yet. Closing the window ends
//! Barre.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Quit,
}

/// Cannot be made.
pub struct Tray;

impl Tray {
    /// Always `None`.
    pub fn new(_name: &str, _chosen: impl Fn(TrayEvent) + Send + 'static) -> Option<Self> {
        None
    }

    pub fn set_unread(&self, _unread: bool) {}
}
