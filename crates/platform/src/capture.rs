//! Keeps a window out of screenshots and shared screens.

use std::ffi::c_void;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
};

/// `window` is the handle of a window of this process. False if Windows refuses.
pub fn hide_from_capture(window: isize, hidden: bool) -> bool {
    let wanted = match hidden {
        true => WDA_EXCLUDEFROMCAPTURE,
        false => WDA_NONE,
    };
    // SAFETY: Windows checks the handle and refuses one that is not ours.
    unsafe { SetWindowDisplayAffinity(HWND(window as *mut c_void), wanted) }.is_ok()
}
