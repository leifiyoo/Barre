//! The icon that stays when the window is closed: in the panel on Linux, and
//! the Dock on macOS, which is there anyway.

#[cfg_attr(target_os = "macos", path = "tray/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "tray/linux.rs")]
mod icon;

pub use icon::Tray;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Quit,
}
