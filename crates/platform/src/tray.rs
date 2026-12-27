//! The icon next to the clock.

use barre_i18n::t;
use std::cell::RefCell;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetMessageW, HICON, IDI_APPLICATION, LoadIconW, MF_STRING, MSG, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetForegroundWindow,
    SetMenuDefaultItem, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_APP,
    WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_NULL, WNDCLASSW, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::badge::{Picture, picture};

/// What Windows sends about our icon.
const ICON: u32 = WM_APP + 1;
/// The keyboard chose the icon. It is `NIN_SELECT` with the key flag.
const KEY_SELECT: u32 = NIN_SELECT + 1;
/// Says whether the icon has the dot.
const UNREAD: u32 = WM_APP + 2;
const OPEN: usize = 1;
const QUIT: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    Open,
    Quit,
}

type Chosen = Box<dyn Fn(TrayEvent)>;

struct Shown {
    chosen: Chosen,
    /// What Windows sends after the taskbar was made anew.
    again: u32,
    name: String,
    unread: bool,
}

thread_local! {
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// Shows the icon until it is dropped.
pub struct Tray {
    window: isize,
    thread: Option<JoinHandle<()>>,
}

impl Tray {
    /// `name` is the tooltip. `chosen` runs on a thread of its own and must not
    /// panic. `None` if Windows makes no window.
    pub fn new(name: &str, chosen: impl Fn(TrayEvent) + Send + 'static) -> Option<Self> {
        let name = name.to_owned();
        let (ready, started) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("tray".into())
            .spawn(move || {
                let Some(window) = listen() else {
                    return;
                };
                // SAFETY: the name is a constant that ends with a zero.
                let again = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
                SHOWN.set(Some(Shown {
                    chosen: Box::new(chosen),
                    again,
                    name,
                    unread: false,
                }));
                add(window);
                // Fails only if `new` is gone.
                let _ = ready.send(window.0 as isize);
                run();
                remove(window);
                // SAFETY: this is the thread that made the window.
                let _ = unsafe { DestroyWindow(window) };
            })
            .ok()?;
        Some(Self {
            window: started.recv().ok()?,
            thread: Some(thread),
        })
    }

    /// Puts a dot on the icon, or takes it away.
    pub fn set_unread(&self, unread: bool) {
        let window = HWND(self.window as _);
        let wide = WPARAM(unread.into());
        // SAFETY: it only leaves a message for the thread of the icon.
        let _ = unsafe { PostMessageW(Some(window), UNREAD, wide, LPARAM(0)) };
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let window = HWND(self.window as _);
        // SAFETY: only this message ends the window, and it is sent once.
        let told = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        if told.is_ok()
            && let Some(thread) = self.thread.take()
        {
            // A panic there was reported already.
            let _ = thread.join();
        }
    }
}

/// A window that nobody sees. It is not message only, so that it hears when the
/// taskbar is made anew.
fn listen() -> Option<HWND> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(on_message),
        lpszClassName: w!("Barre.Tray"),
        ..Default::default()
    };
    // It fails if the class is there from before, which is fine.
    // SAFETY: the name and the procedure live as long as the program.
    unsafe { RegisterClassW(&class) };
    // SAFETY: the class name is a constant that ends with a zero.
    unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("Barre.Tray"),
            PCWSTR::null(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            None,
        )
    }
    .ok()
}

fn entry(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

/// Fails while Windows has no taskbar yet. It says when there is one.
fn add(window: HWND) {
    let mut data = entry(window);
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
    data.uCallbackMessage = ICON;
    data.hIcon = face();
    SHOWN.with_borrow(|shown| {
        let name = shown
            .as_ref()
            .map(|shown| shown.name.as_str())
            .unwrap_or("");
        // The last place stays zero.
        let room = data.szTip.len() - 1;
        for (place, unit) in data.szTip.iter_mut().take(room).zip(name.encode_utf16()) {
            *place = unit;
        }
    });
    // SAFETY: `data` is filled and lives until the call is over.
    let added = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
    if added.as_bool() {
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        // SAFETY: as above.
        let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &data) };
    }
}

/// The picture of the icon, with the dot while there is unread mail.
fn face() -> HICON {
    let unread = SHOWN.with_borrow(|shown| shown.as_ref().is_some_and(|one| one.unread));
    let which = if unread {
        Picture::Unread
    } else {
        Picture::Plain
    };
    // A test has no icon of its own.
    // SAFETY: this icon is part of Windows.
    let any = || unsafe { LoadIconW(None, IDI_APPLICATION) }.ok();
    picture(which).or_else(any).unwrap_or_default()
}

/// Draws the icon anew.
fn change(window: HWND) {
    let mut data = entry(window);
    data.uFlags = NIF_ICON;
    data.hIcon = face();
    // Fails while there is no icon, and `add` will draw it right.
    // SAFETY: `data` is filled and lives until the call is over.
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

fn remove(window: HWND) {
    let data = entry(window);
    // SAFETY: as above.
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &data) };
}

/// The menu at the icon. `None` if the user chose nothing.
fn ask(window: HWND, at: POINT) -> Option<TrayEvent> {
    // SAFETY: the menu is destroyed below.
    let menu = unsafe { CreatePopupMenu() }.ok()?;
    let open = HSTRING::from(t("Open Barre"));
    // SAFETY: the menu is ours and the text lives until the call is over.
    let _ = unsafe { AppendMenuW(menu, MF_STRING, OPEN, &open) };
    // SAFETY: as above.
    let quit = HSTRING::from(t("Quit"));
    // SAFETY: as above.
    let _ = unsafe { AppendMenuW(menu, MF_STRING, QUIT, &quit) };
    // SAFETY: the menu is ours.
    let _ = unsafe { SetMenuDefaultItem(menu, OPEN as u32, 0) };
    // Without it, the menu stays when the user clicks elsewhere.
    // SAFETY: the window is ours.
    let _ = unsafe { SetForegroundWindow(window) };
    let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
    // SAFETY: the menu and the window are ours.
    let chosen = unsafe { TrackPopupMenu(menu, flags, at.x, at.y, None, window, None) };
    // SAFETY: the window is ours.
    let _ = unsafe { PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0)) };
    // SAFETY: the menu is ours and is destroyed once.
    let _ = unsafe { DestroyMenu(menu) };
    match usize::try_from(chosen.0) {
        Ok(OPEN) => Some(TrayEvent::Open),
        Ok(QUIT) => Some(TrayEvent::Quit),
        _ => None,
    }
}

/// Runs until the window is asked to close.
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

fn tell(event: TrayEvent) {
    SHOWN.with_borrow(|shown| {
        if let Some(shown) = shown {
            (shown.chosen)(event);
        }
    });
}

extern "system" fn on_message(window: HWND, message: u32, wide: WPARAM, long: LPARAM) -> LRESULT {
    match message {
        ICON => {
            // The low half says what happened.
            match (long.0 as u32) & 0xFFFF {
                NIN_SELECT | KEY_SELECT => tell(TrayEvent::Open),
                WM_CONTEXTMENU => {
                    // Two signed halves, for screens left of or above the first.
                    let at = POINT {
                        x: i32::from(wide.0 as u16 as i16),
                        y: i32::from((wide.0 >> 16) as u16 as i16),
                    };
                    if let Some(event) = ask(window, at) {
                        tell(event);
                    }
                }
                _ => {}
            }
            return LRESULT(0);
        }
        UNREAD => {
            SHOWN.with_borrow_mut(|shown| {
                if let Some(shown) = shown {
                    shown.unread = wide.0 != 0;
                }
            });
            change(window);
            return LRESULT(0);
        }
        WM_CLOSE => {
            // SAFETY: it only leaves a message for this thread.
            unsafe { PostQuitMessage(0) };
            return LRESULT(0);
        }
        WM_DESTROY => SHOWN.with_borrow_mut(|shown| *shown = None),
        _ if SHOWN.with_borrow(|shown| shown.as_ref().is_some_and(|one| one.again == message)) => {
            add(window);
        }
        _ => {}
    }
    // SAFETY: these are the values that Windows called us with.
    unsafe { DefWindowProcW(window, message, wide, long) }
}

#[cfg(test)]
mod tests;
