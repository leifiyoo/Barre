//! Rules that Barre sets for its own process before it does anything else.

use windows::Win32::System::Diagnostics::Debug::{
    SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SetErrorMode,
};
use windows::Win32::System::ErrorReporting::{WER_FAULT_REPORTING, WerSetFlags};
use windows::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, SetDefaultDllDirectories, SetDllDirectoryW,
};
use windows::core::w;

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
