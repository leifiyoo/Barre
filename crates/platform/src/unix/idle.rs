//! How long nobody touched the mouse or the keyboard.
//!
//! On Linux only GNOME is asked, which Ubuntu uses. Elsewhere this stays zero,
//! and Barre still locks when the screen locks or the computer sleeps.

use std::time::Duration;

/// Zero if the system does not say.
#[cfg(target_os = "macos")]
pub fn idle_time() -> Duration {
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn CGEventSourceSecondsSinceLastEventType(state: i32, event: u32) -> f64;
    }
    /// `kCGEventSourceStateCombinedSessionState` and `kCGAnyInputEventType`.
    const SESSION: i32 = 0;
    const ANY_INPUT: u32 = u32::MAX;
    // SAFETY: it takes two numbers and gives one back.
    let seconds = unsafe { CGEventSourceSecondsSinceLastEventType(SESSION, ANY_INPUT) };
    Duration::try_from_secs_f64(seconds).unwrap_or_default()
}

/// Zero if the system does not say.
#[cfg(target_os = "linux")]
pub fn idle_time() -> Duration {
    use std::sync::OnceLock;

    use zbus::blocking::Connection;

    static BUS: OnceLock<Option<Connection>> = OnceLock::new();
    let asked = BUS.get_or_init(|| Connection::session().ok()).as_ref();
    let answer = asked.and_then(|bus| {
        bus.call_method(
            Some("org.gnome.Mutter.IdleMonitor"),
            "/org/gnome/Mutter/IdleMonitor/Core",
            Some("org.gnome.Mutter.IdleMonitor"),
            "GetIdletime",
            &(),
        )
        .ok()
    });
    let milliseconds = answer.and_then(|answer| answer.body().deserialize::<u64>().ok());
    Duration::from_millis(milliseconds.unwrap_or_default())
}
