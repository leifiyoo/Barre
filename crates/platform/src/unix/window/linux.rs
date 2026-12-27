//! Wayland has no way to do either, and X11 only with some desktops.

use raw_window_handle::WindowHandle;

/// There is none, because `draw` never works.
pub enum Curtain {}

impl Curtain {
    pub fn draw(_window: WindowHandle) -> Option<Self> {
        None
    }
}

/// Only macOS needs help to lay a window over the whole screen.
pub fn cover_screen(_window: WindowHandle) -> Option<fn()> {
    None
}

/// Only macOS brings glass of its own.
pub fn has_system_glass() -> bool {
    false
}

pub fn dress(_window: WindowHandle, _glass: bool, _dark: Option<bool>) -> Option<fn()> {
    None
}
