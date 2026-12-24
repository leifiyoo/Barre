//! Keeps the window out of screenshots, if the user wants that.

use barre_platform::capture::hide_from_capture;
use gpui::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

pub fn hide(window: &Window, hidden: bool) {
    let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
    let done = match handle {
        Ok(RawWindowHandle::Win32(handle)) => hide_from_capture(handle.hwnd.get(), hidden),
        _ => false,
    };
    if hidden && !done {
        barre_core::log::note("Windows does not hide the window from screenshots");
    }
}
