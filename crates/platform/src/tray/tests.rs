use std::time::Duration;

use super::*;

#[test]
fn a_click_on_the_icon_opens_and_other_mouse_news_do_nothing() {
    let (told, events) = mpsc::channel();
    let tray = Tray::new("Barre test", move |event| told.send(event).unwrap()).unwrap();
    let window = HWND(tray.window as _);
    // A mouse that only moves over it, then a click.
    for what in [0x0200, NIN_SELECT] {
        let long = LPARAM(what as isize);
        // SAFETY: the tray keeps the window.
        unsafe { PostMessageW(Some(window), ICON, WPARAM(0), long) }.unwrap();
    }
    let first = events.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(first, TrayEvent::Open);
    drop(tray);
    assert!(events.try_recv().is_err());
}
