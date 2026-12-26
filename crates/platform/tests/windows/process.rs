//! The rules of a process hold in a process of their own.
#![allow(clippy::unwrap_used)]

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::process::{Command, exit};
use std::{env, fs};

use barre_platform::capture::hide_from_capture;
use barre_platform::process::{disable_crash_dumps, restrict_dll_search};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Diagnostics::Debug::{GetErrorMode, SEM_NOGPFAULTERRORBOX};
use windows::Win32::System::ErrorReporting::WerGetFlags;
use windows::Win32::System::LibraryLoader::LoadLibraryW;
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GetWindowDisplayAffinity, WINDOW_EX_STYLE, WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

const PLANTED: &str = "barre-planted.dll";

fn loads(name: &str) -> bool {
    let name: Vec<u16> = Path::new(name)
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    // SAFETY: the text ends with a zero and outlives the call. The library is one of
    // Windows itself.
    unsafe { LoadLibraryW(PCWSTR(name.as_ptr())) }.is_ok()
}

/// What this program does when it started itself.
fn child(task: &str) -> i32 {
    match task {
        "loose" => i32::from(loads(PLANTED)),
        "strict" => {
            assert!(restrict_dll_search());
            // Those of Windows still load.
            assert!(loads("winhttp.dll"));
            i32::from(loads(PLANTED))
        }
        other => panic!("{other}"),
    }
}

fn dlls_come_only_from_trusted_folders() {
    let folder = env::temp_dir().join(format!("barre-dll-{}", std::process::id()));
    fs::create_dir_all(&folder).unwrap();
    let real = Path::new(&env::var_os("SystemRoot").unwrap()).join("System32\\version.dll");
    fs::copy(real, folder.join(PLANTED)).unwrap();
    let run = |task: &str| {
        let program = env::current_exe().unwrap();
        let mut command = Command::new(program);
        command.arg(task).current_dir(&folder).env("PATH", &folder);
        command.status().unwrap().code()
    };
    let (loose, strict) = (run("loose"), run("strict"));
    fs::remove_dir_all(&folder).unwrap();
    // The first one shows that the attempt itself is right.
    assert_eq!((loose, strict), (Some(1), Some(0)));
}

fn crashes_are_not_reported() {
    assert!(disable_crash_dumps());
    // SAFETY: it only reads a setting of this process.
    let mode = unsafe { GetErrorMode() };
    assert_ne!(mode & SEM_NOGPFAULTERRORBOX.0, 0);
    // SAFETY: this handle stands for the process itself and is always valid.
    let own = unsafe { GetCurrentProcess() };
    // SAFETY: the handle is valid.
    let flags = unsafe { WerGetFlags(own) }.unwrap();
    assert_eq!(flags.0 & 1, 1);
}

fn a_window_stays_out_of_screenshots() {
    // SAFETY: a class of Windows, and no pointers that outlive the call.
    let window = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!("Barre"),
            WS_OVERLAPPED,
            0,
            0,
            10,
            10,
            None,
            None,
            None,
            None,
        )
    }
    .unwrap();
    let shown = |window: HWND| {
        let mut how = 0;
        // SAFETY: the window lives, and `how` outlives the call.
        unsafe { GetWindowDisplayAffinity(window, &mut how) }.unwrap();
        how
    };
    let handle = window.0 as isize;
    assert!(hide_from_capture(handle, true));
    assert_eq!(shown(window), 0x11);
    assert!(hide_from_capture(handle, false));
    assert_eq!(shown(window), 0);
    // SAFETY: it is ours and was not destroyed yet.
    unsafe { DestroyWindow(window) }.unwrap();
    assert!(!hide_from_capture(handle, true));
}

pub fn main() {
    if let Some(task) = env::args().nth(1).filter(|task| !task.starts_with('-')) {
        exit(child(&task));
    }
    dlls_come_only_from_trusted_folders();
    crashes_are_not_reported();
    a_window_stays_out_of_screenshots();
    println!("3 rules hold");
}
