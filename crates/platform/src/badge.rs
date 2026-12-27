//! The dot that says there is unread mail.

use barre_i18n::t;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList};
use windows::Win32::UI::WindowsAndMessaging::{HICON, LoadIconW};
use windows::core::{HSTRING, PCWSTR};

/// The icons of the program, as `build.rs` of the app numbers them.
#[derive(Clone, Copy)]
pub(crate) enum Picture {
    Plain = 1,
    /// The icon of the program with the dot.
    Unread = 2,
    Dot = 3,
}

/// `None` in a program without the icon, such as a test.
pub(crate) fn picture(which: Picture) -> Option<HICON> {
    // SAFETY: it asks for this program.
    let program = unsafe { GetModuleHandleW(None) }.ok()?;
    let number = PCWSTR(std::ptr::without_provenance(which as usize));
    // SAFETY: a number in place of a name is what Windows expects.
    unsafe { LoadIconW(Some(program.into()), number) }.ok()
}

/// Puts the dot on the button of the window in the taskbar, or takes it away.
/// It waits for the taskbar, so keep it off the thread of the window. False if
/// Windows did not take it, for example because the window has no button.
pub fn mark_taskbar(window: isize, unread: bool) -> bool {
    // SAFETY: undone below, on the same thread.
    let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
    let done = overlay(HWND(window as _), unread).is_ok();
    if initialized {
        // SAFETY: the call above succeeded, and what was made with it is gone.
        unsafe { CoUninitialize() };
    }
    done
}

fn overlay(window: HWND, unread: bool) -> windows::core::Result<()> {
    // SAFETY: the class and the interface belong together.
    let taskbar: ITaskbarList3 =
        unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }?;
    // SAFETY: the object was just made.
    unsafe { taskbar.HrInit() }?;
    let dot = unread.then(|| picture(Picture::Dot)).flatten();
    let says = if dot.is_some() {
        HSTRING::from(t("Unread mail"))
    } else {
        HSTRING::new()
    };
    // SAFETY: the icon is shared and never destroyed, and no icon takes the old
    // one away.
    unsafe { taskbar.SetOverlayIcon(window, dot.unwrap_or_default(), &says) }
}
