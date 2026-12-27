//! `NSWindow`, for the opening, and Apple's own glass behind the main window.

use objc2::rc::{Allocated, Retained};
use objc2::runtime::AnyClass;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua,
    NSAutoresizingMaskOptions, NSScreen, NSView, NSWindow, NSWindowAnimationBehavior,
    NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{NSObjectProtocol, NSRect};
use raw_window_handle::{RawWindowHandle, WindowHandle};

/// Keeps a window invisible where it is, with its shadow, until it is dropped.
pub struct Curtain(Retained<NSWindow>);

impl Curtain {
    pub fn draw(window: WindowHandle) -> Option<Self> {
        let window = view(window)?.window()?;
        window.setAlphaValue(0.0);
        Some(Self(window))
    }
}

impl Drop for Curtain {
    fn drop(&mut self) {
        self.0.setAlphaValue(1.0);
    }
}

/// macOS 26 and later have it.
pub fn has_system_glass() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some()
}

/// Lays the system's own glass behind all that the window paints, so it shows where
/// nothing is painted, or takes it away. `dark` is the choice of the user, `None` to
/// go with the system. Glass and title bar follow it.
///
/// Returns the work, as `cover_screen` does: macOS tells GPUI about a new appearance
/// at once.
pub fn dress(
    window: WindowHandle,
    glass: bool,
    dark: Option<bool>,
) -> Option<impl FnOnce() + use<>> {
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
        behind(&view, glass);
    })
}

fn behind(view: &NSView, glass: bool) {
    let Some(class) = AnyClass::get(c"NSGlassEffectView") else {
        return;
    };
    // SAFETY: the view of GPUI lies in the content view of its window.
    let Some(parent) = (unsafe { view.superview() }) else {
        return;
    };
    let old = parent.subviews().iter().find(|it| it.isKindOfClass(class));
    match old {
        Some(old) if !glass => old.removeFromSuperview(),
        None if glass => {
            // SAFETY: `NSGlassEffectView` is an `NSView`, made like every other.
            let pane: Allocated<NSView> = unsafe { msg_send![class, alloc] };
            // SAFETY: the way to set up every view.
            let pane: Retained<NSView> = unsafe { msg_send![pane, initWithFrame: parent.bounds()] };
            pane.setAutoresizingMask(
                NSAutoresizingMaskOptions::ViewWidthSizable
                    | NSAutoresizingMaskOptions::ViewHeightSizable,
            );
            parent.addSubview_positioned_relativeTo(&pane, NSWindowOrderingMode::Below, Some(view));
        }
        _ => {}
    }
}

/// Lays the window over all of its screen, also over the menu bar, the notch and the Dock,
/// without a frame and a shadow. macOS keeps windows with a title bar below the menu bar
/// and rounds their corners, and GPUI makes no others.
///
/// Returns the work instead of doing it: the window tells GPUI about its new size at once,
/// so nothing of GPUI may be in use then.
pub fn cover_screen(window: WindowHandle) -> Option<impl FnOnce() + use<>> {
    let marker = MainThreadMarker::new()?;
    let view = view(window)?;
    let window = view.window()?;
    Some(move || {
        window.setAnimationBehavior(NSWindowAnimationBehavior::None);
        let panel = window.styleMask() & NSWindowStyleMask::NonactivatingPanel;
        window.setStyleMask(NSWindowStyleMask::Borderless | panel);
        window.setHasShadow(false);
        // Otherwise clicks fall through where nothing is drawn yet.
        window.setIgnoresMouseEvents(false);
        if let Some(screen) = screen_of(window.frame(), marker) {
            window.setFrame_display(screen, true);
        }
        // Lost with the title bar, and with it the keyboard.
        window.makeFirstResponder(Some(&view));
    })
}

/// The one below the middle of the window. The window itself knows only once it is shown.
fn screen_of(window: NSRect, marker: MainThreadMarker) -> Option<NSRect> {
    let x = window.origin.x + window.size.width / 2.0;
    let y = window.origin.y + window.size.height / 2.0;
    let within = |from: f64, length: f64, at: f64| (from..from + length).contains(&at);
    let screens = NSScreen::screens(marker);
    let below = screens.iter().map(|screen| screen.frame()).find(|frame| {
        within(frame.origin.x, frame.size.width, x) && within(frame.origin.y, frame.size.height, y)
    });
    below.or_else(|| Some(NSScreen::mainScreen(marker)?.frame()))
}

fn view(window: WindowHandle) -> Option<Retained<NSView>> {
    let RawWindowHandle::AppKit(handle) = window.as_raw() else {
        return None;
    };
    // SAFETY: a `WindowHandle` promises that its view is alive while it is borrowed, and
    // from here on it is retained.
    unsafe { Retained::retain(handle.ns_view.as_ptr().cast()) }
}
