//! Nothing to do: the title bar is drawn by the system or by GPUI.

use raw_window_handle::WindowHandle;

/// Only the title bar of macOS needs to be told about the theme.
pub fn dress(_window: WindowHandle, _dark: Option<bool>) -> Option<fn()> {
    None
}
