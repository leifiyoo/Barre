//! Opens the window of the opening over the whole screen, and keeps the one of Barre away.

use std::cell::Cell;
use std::rc::Rc;

use barre_platform::window::{Curtain, cover_screen};
use gpui::{
    AnyWindowHandle, App, AppContext, Bounds, Pixels, PlatformDisplay, Size, Task, Window,
    WindowBackgroundAppearance, WindowBounds, WindowDecorations, WindowKind, WindowOptions, px,
};
// Not imported, because its method would hide the one of GPUI.
use raw_window_handle as system;

use super::intro::Intro;

/// The title bar of Windows, which GPUI leaves out of the bounds.
const BAR: f32 = if cfg!(windows) { 32.0 } else { 0.0 };

/// The window of Barre, while the opening is on the screen.
pub enum Home {
    /// It is there already, at a place on this screen, and invisible where the system can do
    /// that.
    Waits(AnyWindowHandle, Bounds<Pixels>, Option<Curtain>),
    /// It comes afterwards, in this size.
    Later(Size<Pixels>, Option<Opens>),
}

/// Opens the window of Barre. The task ends once it is there.
pub type Opens = Box<dyn FnOnce(&mut App) -> Task<()>>;

/// Opens over the screen that `over` is on and hides that window until it ends. Without a
/// window from the system Barre goes on without it.
pub fn open_intro(over: &Window, curtain: Option<Curtain>, cx: &mut App) -> Task<()> {
    let Some(display) = over.display(cx) else {
        return Task::ready(());
    };
    let mut place = over.bounds();
    place.origin -= display.bounds().origin;
    place.origin.y -= px(BAR);
    place.size.height += px(BAR);
    let curtain =
        curtain.or_else(|| Curtain::draw(system::HasWindowHandle::window_handle(over).ok()?));
    let opening = open(
        Home::Waits(over.window_handle(), place, curtain),
        &*display,
        cx,
    );
    // Without a window the curtain is gone as well, and Barre is seen again.
    cx.spawn(async move |_| {
        opening.await;
    })
}

/// Opens before there is a window of Barre, because the system cannot hide one. `opens` is
/// called in the end, and also if the opening does not come.
pub fn open_intro_first(
    display: &dyn PlatformDisplay,
    size: Size<Pixels>,
    opens: Opens,
    cx: &mut App,
) {
    let opens = Rc::new(Cell::new(Some(opens)));
    let later = opens.clone();
    let once: Opens = Box::new(move |cx| match later.take() {
        Some(opens) => opens(cx),
        None => Task::ready(()),
    });
    let opening = open(Home::Later(size, Some(once)), display, cx);
    cx.spawn(async move |cx| {
        if !opening.await
            && let Some(opens) = opens.take()
        {
            cx.update(opens).await;
        }
    })
    .detach();
}

/// False if the system gives no window.
fn open(home: Home, display: &dyn PlatformDisplay, cx: &mut App) -> Task<bool> {
    let screen = display.bounds();
    // Wayland lets no window choose its place, but a maximized one covers all that is free.
    // Behind one in full screen it would show black instead of the desktop.
    let bounds = match cx.compositor_name() {
        "Wayland" => WindowBounds::Maximized(screen),
        _ => WindowBounds::Windowed(screen),
    };
    let options = WindowOptions {
        window_bounds: Some(bounds),
        display_id: Some(display.id()),
        titlebar: None,
        kind: WindowKind::PopUp,
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        focus: true,
        // There it is shown once it covers the screen.
        show: !cfg!(target_os = "macos"),
        ..WindowOptions::default()
    };
    let opening = cx.open_window(options, move |window, cx| {
        let handle = window.window_handle();
        let cover = system::HasWindowHandle::window_handle(window).map(cover_screen);
        if let Ok(Some(cover)) = cover {
            cx.spawn(async move |cx| {
                cover();
                // Fails only if it is gone already.
                let _ = handle.update(cx, |_, window, _| window.activate_window());
            })
            .detach();
        } else {
            window.activate_window();
        }
        cx.new(|cx| Intro::new(home, window, cx))
    });
    cx.spawn(async move |_| opening.await.is_ok())
}
