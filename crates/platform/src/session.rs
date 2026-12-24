//! Tells when Windows locks or goes to sleep.

use std::cell::RefCell;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Power::{
    HPOWERNOTIFY, RegisterSuspendResumeNotification, UnregisterSuspendResumeNotification,
};
use windows::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DEVICE_NOTIFY_WINDOW_HANDLE, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageW, HWND_MESSAGE, MSG, PBT_APMSUSPEND, PostMessageW, PostQuitMessage, RegisterClassW,
    WINDOW_EX_STYLE, WINDOW_STYLE, WM_CLOSE, WM_DESTROY, WM_POWERBROADCAST, WM_WTSSESSION_CHANGE,
    WNDCLASSW, WTS_SESSION_LOCK,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("BarreSession");

thread_local! {
    /// Of the one window on this thread.
    static CALLBACK: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Dropping it ends the messages.
pub struct SessionWatch {
    /// The handle as a number, because it is used from another thread.
    window: isize,
    thread: Option<JoinHandle<()>>,
}

/// Calls back when Windows is locked or goes to sleep, on a thread of its own.
/// The callback must return quickly and must not panic. `None` if Windows
/// refuses.
pub fn on_session_lock(callback: impl Fn() + Send + 'static) -> Option<SessionWatch> {
    let (ready, started) = mpsc::channel();
    let thread = thread::Builder::new()
        .name("session".into())
        .spawn(move || {
            CALLBACK.set(Some(Box::new(callback)));
            let Some(window) = Listening::start() else {
                return;
            };
            if ready.send(window.handle.0 as isize).is_ok() {
                run();
            }
        })
        .ok()?;
    Some(SessionWatch {
        window: started.recv().ok()?,
        thread: Some(thread),
    })
}

impl Drop for SessionWatch {
    fn drop(&mut self) {
        let window = HWND(self.window as _);
        // SAFETY: only this message ends the window, and it is sent once, so
        // the handle is still ours.
        let asked = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        if asked.is_ok()
            && let Some(thread) = self.thread.take()
        {
            // A panic there was reported already.
            let _ = thread.join();
        }
    }
}

/// A window that nobody sees and that only gets messages.
struct Listening {
    handle: HWND,
    power: Option<HPOWERNOTIFY>,
}

impl Listening {
    fn start() -> Option<Self> {
        let class = WNDCLASSW {
            lpfnWndProc: Some(on_message),
            lpszClassName: CLASS,
            ..Default::default()
        };
        // It fails if the class is there from before, which is fine.
        // SAFETY: the name and the procedure live as long as the program.
        unsafe { RegisterClassW(&class) };
        // SAFETY: the class name is a constant that ends with a zero.
        let handle = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }
        .ok()?;
        let mut window = Self {
            handle,
            power: None,
        };
        // SAFETY: the window is ours and exists.
        unsafe { WTSRegisterSessionNotification(handle, NOTIFY_FOR_THIS_SESSION) }.ok()?;
        let recipient = HANDLE(handle.0);
        // Without it, the idle time still locks after waking up.
        // SAFETY: the window is ours, and `Drop` ends this before it is gone.
        window.power =
            unsafe { RegisterSuspendResumeNotification(recipient, DEVICE_NOTIFY_WINDOW_HANDLE) }
                .ok();
        Some(window)
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        if let Some(power) = self.power.take() {
            // SAFETY: the handle is from the registration and is used once.
            let _ = unsafe { UnregisterSuspendResumeNotification(power) };
        }
        // SAFETY: this runs on the thread that made the window.
        let _ = unsafe { WTSUnRegisterSessionNotification(self.handle) };
        // SAFETY: as above. It fails if the window is closed already.
        let _ = unsafe { DestroyWindow(self.handle) };
    }
}

/// Until the window is asked to close.
fn run() {
    let mut message = MSG::default();
    loop {
        // SAFETY: `message` is valid for writing.
        let more = unsafe { GetMessageW(&mut message, None, 0, 0) };
        // 0 is the end and -1 an error.
        if more.0 <= 0 {
            return;
        }
        // SAFETY: Windows just filled it in.
        unsafe { DispatchMessageW(&message) };
    }
}

extern "system" fn on_message(window: HWND, message: u32, wide: WPARAM, long: LPARAM) -> LRESULT {
    let locks = message == WM_WTSSESSION_CHANGE && wide.0 == WTS_SESSION_LOCK as usize;
    let sleeps = message == WM_POWERBROADCAST && wide.0 == PBT_APMSUSPEND as usize;
    if locks || sleeps {
        CALLBACK.with_borrow(|callback| {
            if let Some(callback) = callback {
                callback();
            }
        });
    }
    if message == WM_CLOSE {
        // `Listening` ends the window when the loop is over.
        // SAFETY: it only leaves a message for this thread.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }
    if message == WM_DESTROY {
        CALLBACK.with_borrow_mut(|callback| *callback = None);
    }
    // SAFETY: these are the values that Windows called us with.
    unsafe { DefWindowProcW(window, message, wide, long) }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use windows::Win32::UI::WindowsAndMessaging::{PBT_APMRESUMEAUTOMATIC, WTS_SESSION_UNLOCK};

    use super::*;

    fn post(watch: &SessionWatch, message: u32, what: u32) {
        let window = HWND(watch.window as _);
        // SAFETY: the watch keeps the window.
        let sent = unsafe { PostMessageW(Some(window), message, WPARAM(what as usize), LPARAM(0)) };
        sent.unwrap();
    }

    #[test]
    fn it_tells_of_locking_and_sleeping_and_of_nothing_else() {
        for _ in 0..2 {
            let (tell, told) = mpsc::channel();
            let watch = on_session_lock(move || tell.send(()).unwrap()).unwrap();
            post(&watch, WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK);
            post(&watch, WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC);
            for (message, what) in [
                (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK),
                (WM_POWERBROADCAST, PBT_APMSUSPEND),
            ] {
                post(&watch, message, what);
                told.recv_timeout(Duration::from_secs(5)).unwrap();
            }
            // Ends the window and its thread, and with it the callback.
            drop(watch);
            assert_eq!(told.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        }
    }
}
