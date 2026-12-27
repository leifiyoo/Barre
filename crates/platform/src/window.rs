//! Takes a window from the screen while the program goes on.

use raw_window_handle::{RawWindowHandle, WindowHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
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

/// Keeps a window invisible where it is, without an animation, until it is dropped. The
/// window keeps its place, its order and its button in the taskbar.
pub struct Curtain(HWND);

impl Curtain {
    /// `None` if Windows refuses.
    pub fn draw(window: WindowHandle) -> Option<Self> {
        let RawWindowHandle::Win32(handle) = window.as_raw() else {
            return None;
        };
        let window = HWND(handle.hwnd.get() as _);
        cloak(window, true).then_some(Self(window))
    }
}

impl Drop for Curtain {
    fn drop(&mut self) {
        cloak(self.0, false);
    }
}

fn cloak(window: HWND, cloaked: bool) -> bool {
    let value = i32::from(cloaked);
    // SAFETY: `value` is the BOOL that this attribute asks for, and lives until the call
    // is over. A window that is gone is only an error.
    let done = unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_CLOAK,
            (&raw const value).cast(),
            size_of_val(&value) as u32,
        )
    };
    done.is_ok()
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

/// A minimized window does not tell where it was before.
pub fn is_minimized(window: isize) -> bool {
    // SAFETY: as above.
    unsafe { IsIconic(HWND(window as _)) }.as_bool()
}
