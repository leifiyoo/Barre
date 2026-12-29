//! `NSWindow`, for the title bar.

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSView,
};
use raw_window_handle::{RawWindowHandle, WindowHandle};

/// Gives the title bar the light or dark of the app's theme. `dark` is the choice of
/// the user, `None` to go with the system.
///
/// Returns the work instead of doing it: macOS tells GPUI about a new appearance at
/// once, so nothing of GPUI may be in use then.
pub fn dress(window: WindowHandle, dark: Option<bool>) -> Option<impl FnOnce() + use<>> {
    MainThreadMarker::new()?;
    let view = view(window)?;
    Some(move || {
        if let Some(window) = view.window() {
            // SAFETY: both are constants of AppKit.
            let name = dark.map(|dark| unsafe {
                match dark {
                    true => NSAppearanceNameDarkAqua,
                    false => NSAppearanceNameAqua,
                }
            });
            let look = name.and_then(NSAppearance::appearanceNamed);
            window.setAppearance(look.as_deref());
        }
    })
}

fn view(window: WindowHandle) -> Option<Retained<NSView>> {
    let RawWindowHandle::AppKit(handle) = window.as_raw() else {
        return None;
    };
    // SAFETY: a `WindowHandle` promises that its view is alive while it is borrowed, and
    // from here on it is retained.
    unsafe { Retained::retain(handle.ns_view.as_ptr().cast()) }
}
