//! Takes a window from the screen while the program goes on.

use raw_window_handle::WindowHandle;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SW_HIDE, SW_SHOW, ShowWindowAsync};

/// Takes the window from the screen and the taskbar. The program goes on.
pub fn hide_window(window: isize) {
    // Later, because the caller may be inside of a message of this window.
    // SAFETY: a window that is gone is only an error.
    let _ = unsafe { ShowWindowAsync(HWND(window as _), SW_HIDE) };
}

pub fn show_window(window: isize) {
    // SAFETY: as above.
    let _ = unsafe { ShowWindowAsync(HWND(window as _), SW_SHOW) };
}

/// Only the title bar of macOS needs to be told about the theme.
pub fn dress(_window: WindowHandle, _dark: Option<bool>) -> Option<fn()> {
    None
}

/// A minimized window does not tell where it was before.
pub fn is_minimized(window: isize) -> bool {
    // SAFETY: as above.
    unsafe { IsIconic(HWND(window as _)) }.as_bool()
}
