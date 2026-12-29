//! What a window cannot do by itself. Linux cannot hide one, so
//! nothing here may be the only way back to a window.

#[cfg_attr(target_os = "macos", path = "window/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "window/linux.rs")]
mod over;

pub use over::dress;

pub fn hide_window(_window: isize) {}

pub fn show_window(_window: isize) {}

pub fn is_minimized(_window: isize) -> bool {
    false
}
