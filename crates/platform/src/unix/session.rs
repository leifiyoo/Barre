//! Tells when the screen locks or the computer slept.
//!
//! It looks every few seconds: the screen saver of GNOME and KDE, the session of
//! macOS, and for a jump of the clock, which only sleep makes.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime};

const LOOK: Duration = Duration::from_secs(2);
/// Far longer than a busy computer lets a thread wait.
const SLEPT: Duration = Duration::from_secs(60);

/// Dropping it ends the watch.
pub struct SessionWatch {
    end: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

/// Calls back when the screen locks, or after the computer slept, on a thread of
/// its own. The callback must return quickly and must not panic.
pub fn on_session_lock(callback: impl Fn() + Send + 'static) -> Option<SessionWatch> {
    let (end, ended) = mpsc::channel();
    let thread = thread::Builder::new()
        .name("session".into())
        .spawn(move || {
            let screen = Screen::open();
            let (mut locked, mut seen) = (screen.locked(), SystemTime::now());
            while ended.recv_timeout(LOOK) == Err(RecvTimeoutError::Timeout) {
                let now = SystemTime::now();
                let slept = now.duration_since(seen).is_ok_and(|gap| gap > SLEPT);
                let is = screen.locked();
                if slept || (is && !locked) {
                    callback();
                }
                (locked, seen) = (is, now);
            }
        })
        .ok()?;
    Some(SessionWatch {
        end: Some(end),
        thread: Some(thread),
    })
}

impl Drop for SessionWatch {
    fn drop(&mut self) {
        self.end = None;
        if let Some(thread) = self.thread.take() {
            // A panic there was reported already.
            let _ = thread.join();
        }
    }
}

#[cfg(target_os = "linux")]
struct Screen(Option<zbus::blocking::Connection>);

#[cfg(target_os = "linux")]
impl Screen {
    fn open() -> Self {
        Self(zbus::blocking::Connection::session().ok())
    }

    fn locked(&self) -> bool {
        let savers = [
            ("org.gnome.ScreenSaver", "/org/gnome/ScreenSaver"),
            ("org.freedesktop.ScreenSaver", "/ScreenSaver"),
        ];
        let Some(bus) = &self.0 else {
            return false;
        };
        savers.iter().any(|&(name, path)| {
            let answer = bus.call_method(Some(name), path, Some(name), "GetActive", &());
            answer.is_ok_and(|answer| answer.body().deserialize::<bool>().unwrap_or_default())
        })
    }
}

#[cfg(target_os = "macos")]
struct Screen;

#[cfg(target_os = "macos")]
impl Screen {
    fn open() -> Self {
        Self
    }

    fn locked(&self) -> bool {
        use core_foundation::base::{CFType, TCFType};
        use core_foundation::boolean::CFBoolean;
        use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
        use core_foundation::string::CFString;

        #[link(name = "ApplicationServices", kind = "framework")]
        unsafe extern "C" {
            fn CGSessionCopyCurrentDictionary() -> CFDictionaryRef;
        }
        // SAFETY: it takes nothing.
        let found = unsafe { CGSessionCopyCurrentDictionary() };
        if found.is_null() {
            return false;
        }
        // SAFETY: the function hands over a dictionary that is ours to release.
        let session: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_create_rule(found) };
        let key = CFString::from_static_string("CGSSessionScreenIsLocked");
        let value = session
            .find(&key)
            .and_then(|value| value.downcast::<CFBoolean>());
        value.is_some_and(bool::from)
    }
}
