//! What a window cannot do by itself. macOS can hide one where it is. Linux cannot, so
//! nothing here may be the only way back to a window.

#[cfg_attr(target_os = "macos", path = "window/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "window/linux.rs")]
mod over;

pub use over::{Curtain, cover_screen, dress, has_system_glass};

pub fn hide_window(_window: isize) {}

pub fn show_window(_window: isize) {}

pub fn is_minimized(_window: isize) -> bool {
    false
}
