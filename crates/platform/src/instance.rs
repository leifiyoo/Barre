//! Makes sure that Barre runs once. A second start hands over what it was asked
//! to open and ends.

use std::cell::RefCell;
use std::ffi::c_void;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    FindWindowExW, GetMessageW, GetWindowThreadProcessId, HWND_MESSAGE, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CLOSE, WM_COPYDATA, WM_DESTROY, WNDCLASSW,
};
use windows::core::{HSTRING, PCWSTR};

/// Longer than any path or address that Barre reads.
const LONGEST: usize = 128 * 1024;
/// Tells our message from those of others.
const KIND: usize = 0x4261_7272;
/// The first Barre may still be starting.
const PATIENCE: Duration = Duration::from_secs(5);

type Asked = Box<dyn Fn(String)>;

thread_local! {
    /// Of the one window on this thread.
    static ASKED: RefCell<Option<Asked>> = const { RefCell::new(None) };
}

pub enum Start {
    /// Nobody else runs. Keep it until the end.
    First(Instance),
    /// Another Barre took it over.
    HandedOver,
    /// Another Barre runs but does not answer.
    NoAnswer,
}

/// Hears of later starts. Dropping it lets another Barre start.
pub struct Instance {
    /// The handle as a number, because it is used from another thread.
    window: isize,
    thread: Option<JoinHandle<()>>,
    _alone: Alone,
}

/// `name` is the same for all that must not run side by side. `asked` runs on a
/// thread of its own with what later starts hand over. Any program of the user
/// can send that, so it is checked like a file from a stranger.
pub fn start(name: &str, given: &str, asked: impl Fn(String) + Send + 'static) -> Start {
    let class = HSTRING::from(format!("{name}.Instance"));
    let Some(alone) = Alone::claim(name) else {
        return match hand_over(&class, given) {
            true => Start::HandedOver,
            false => Start::NoAnswer,
        };
    };
    let (ready, started) = mpsc::channel();
    let thread = thread::Builder::new()
        .name("instance".into())
        .spawn(move || {
            ASKED.set(Some(Box::new(asked)));
            if let Some(window) = listen(&class) {
                // Fails only if `start` is gone.
                let _ = ready.send(window.0 as isize);
                run();
                // SAFETY: this is the thread that made the window.
                let _ = unsafe { DestroyWindow(window) };
            }
        });
    // Without the window, a later start only finds nobody who answers.
    Start::First(Instance {
        window: started.recv().unwrap_or_default(),
        thread: thread.ok(),
        _alone: alone,
    })
}

impl Drop for Instance {
    fn drop(&mut self) {
        if self.window == 0 {
            return;
        }
        let window = HWND(self.window as _);
        // SAFETY: only this message ends the window, and it is sent once, so
        // the handle is still ours.
        let told = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        if told.is_ok()
            && let Some(thread) = self.thread.take()
        {
            // A panic there was reported already.
            let _ = thread.join();
        }
    }
}

/// A named object that exists as long as somebody holds it. Windows closes it
/// when the program ends, also after a crash.
struct Alone(HANDLE);

// SAFETY: the handle belongs to the process, not to a thread, and it is only
// closed.
unsafe impl Send for Alone {}

impl Alone {
    /// `None` if somebody else has it.
    fn claim(name: &str) -> Option<Self> {
        let name = HSTRING::from(format!("Local\\{name}"));
        // SAFETY: the name ends with a zero and lives until the call is over.
        let made = unsafe { CreateMutexW(None, false, &name) };
        // SAFETY: it only reads a number of this thread.
        let there = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        // It also fails if another program holds the name in its own way.
        let alone = Self(made.ok()?);
        (!there).then_some(alone)
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        // SAFETY: the handle is ours and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn hand_over(class: &HSTRING, given: &str) -> bool {
    let end = Instant::now() + PATIENCE;
    let window = loop {
        // SAFETY: the class name ends with a zero and lives until the call is
        // over.
        let found = unsafe { FindWindowExW(Some(HWND_MESSAGE), None, class, PCWSTR::null()) };
        match found {
            Ok(window) => break window,
            Err(_) if Instant::now() < end => thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    };
    let mut process = 0;
    // SAFETY: `process` is valid for writing. A window that is gone is an error.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    // Only the program that the user just started may bring one to the front.
    // SAFETY: it only takes a number.
    let _ = unsafe { AllowSetForegroundWindow(process) };
    let Ok(size) = u32::try_from(given.len()) else {
        return false;
    };
    let data = COPYDATASTRUCT {
        dwData: KIND,
        cbData: size,
        lpData: given.as_ptr().cast_mut().cast::<c_void>(),
    };
    let mut taken = 0;
    // SAFETY: Windows copies the text while the call runs, and `data` and
    // `given` live longer. The other side only reads it.
    let sent = unsafe {
        SendMessageTimeoutW(
            window,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM((&raw const data) as isize),
            SMTO_ABORTIFHUNG,
            PATIENCE.as_millis() as u32,
            Some(&mut taken),
        )
    };
    sent.0 != 0 && taken == 1
}

fn listen(class: &HSTRING) -> Option<HWND> {
    let name = PCWSTR(class.as_ptr());
    let about = WNDCLASSW {
        lpfnWndProc: Some(on_message),
        lpszClassName: name,
        ..Default::default()
    };
    // It fails if the class is there from before, which is fine.
    // SAFETY: Windows copies the name, and the procedure lives as long as the
    // program.
    unsafe { RegisterClassW(&about) };
    // SAFETY: the class name lives until the call is over.
    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            name,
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
    .ok()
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
    match message {
        WM_COPYDATA => {
            // SAFETY: with this message, Windows passes a valid struct that
            // lives until we return.
            let data = unsafe { (long.0 as *const COPYDATASTRUCT).as_ref() };
            let Some(text) = data.and_then(text_in) else {
                return LRESULT(0);
            };
            ASKED.with_borrow(|asked| {
                if let Some(asked) = asked {
                    asked(text);
                }
            });
            return LRESULT(1);
        }
        WM_CLOSE => {
            // SAFETY: it only leaves a message for this thread.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        WM_DESTROY => ASKED.with_borrow_mut(|asked| *asked = None),
        _ => {}
    }
    // SAFETY: these are the values that Windows called us with.
    unsafe { DefWindowProcW(window, message, wide, long) }
}

fn text_in(data: &COPYDATASTRUCT) -> Option<String> {
    let size = usize::try_from(data.cbData).ok()?;
    if data.dwData != KIND || size > LONGEST {
        return None;
    }
    if size == 0 || data.lpData.is_null() {
        return Some(String::new());
    }
    // SAFETY: Windows copied this many bytes for us and keeps them until the
    // message is answered.
    let bytes = unsafe { std::slice::from_raw_parts(data.lpData.cast::<u8>(), size) };
    std::str::from_utf8(bytes).ok().map(ToOwned::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_hands_its_argument_to_the_first() {
        let name = format!("BarreTest{}", std::process::id());
        let (tell, told) = mpsc::channel();
        let Start::First(first) = start(&name, "", move |given| tell.send(given).unwrap()) else {
            panic!("somebody else runs");
        };
        for given in ["mailto:mia@example.com", "C:\\Grüße\\a.eml", ""] {
            assert!(matches!(start(&name, given, |_| {}), Start::HandedOver));
            assert_eq!(told.recv_timeout(Duration::from_secs(5)).unwrap(), given);
        }
        let long = "a".repeat(LONGEST + 1);
        assert!(matches!(start(&name, &long, |_| {}), Start::NoAnswer));
        assert!(told.try_recv().is_err());
        drop(first);
        assert!(matches!(start(&name, "", |_| {}), Start::First(_)));
    }
}
