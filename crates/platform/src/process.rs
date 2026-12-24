//! Rules that Barre sets for its own process before it does anything else.

use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows::Win32::System::ErrorReporting::{WER_FAULT_REPORTING, WerSetFlags};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, SetDefaultDllDirectories, SetDllDirectoryW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_SETFOREGROUND, MB_YESNO,
    MessageBoxW,
};
use windows::core::{HSTRING, w};

/// `WER_FAULT_REPORTING_FLAG_NOHEAP`, which the `windows` crate leaves out.
const WITHOUT_HEAP: WER_FAULT_REPORTING = WER_FAULT_REPORTING(1);

/// From now on DLLs come only from the folders of Windows and of Barre. Without
/// this, one that lies in the current folder or in `PATH` could be loaded, such
/// as next to an opened mail file. False if Windows refuses.
pub fn restrict_dll_search() -> bool {
    // SAFETY: it only changes a setting of this process.
    let folders = unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) };
    // SAFETY: the text ends with a zero and is never freed. An empty one takes the
    // current folder out of the older search order.
    let current = unsafe { SetDllDirectoryW(w!("")) };
    folders.is_ok() && current.is_ok()
}

/// A crash leaves no copy of the memory, where mail and keys are in the clear.
/// False if Windows refuses.
pub fn disable_crash_dumps() -> bool {
    // SAFETY: it only changes a setting of this process. Windows 11 then writes
    // neither a report nor a dump, after a wrong memory access and after `abort`.
    // Both were tried. Processes that this one starts get the setting too.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX) };
    // If another Windows reports it all the same, then without the heap.
    // SAFETY: it only changes a setting of this process.
    unsafe { WerSetFlags(WITHOUT_HEAP) }.is_ok()
}

/// Shows a sentence in a small window of Windows and waits until it is closed. For
/// the time when Barre has no window of its own.
pub fn tell(title: &str, text: &str) {
    let (title, text) = (HSTRING::from(title), HSTRING::from(text));
    // SAFETY: both strings live until the call returns.
    unsafe { MessageBoxW(None, &text, &title, MB_OK | MB_ICONERROR) };
}

/// Asks in a small window of Windows. True only after a click on "Yes".
pub fn ask(title: &str, question: &str) -> bool {
    let (title, question) = (HSTRING::from(title), HSTRING::from(question));
    let look = MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND;
    // SAFETY: both strings live until the call returns.
    unsafe { MessageBoxW(None, &question, &title, look) == IDYES }
}
