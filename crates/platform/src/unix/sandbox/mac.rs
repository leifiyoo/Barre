//! The sandbox of macOS, the one that Chrome and Firefox use. Everything is
//! denied but reading the fonts of the system.

use std::ffi::{CStr, c_char, c_int};
use std::io;

use rustix::process::{Resource, Rlimit, setrlimit};

/// No network, no process, no file of the user, no keychain.
const PROFILE: &CStr = c"(version 1)
(deny default)
(allow file-read* (subpath \"/System/Library/Fonts\") (subpath \"/Library/Fonts\"))
(allow sysctl-read)";

unsafe extern "C" {
    fn sandbox_init(profile: *const c_char, flags: u64, error: *mut *mut c_char) -> c_int;
}

pub fn lock_in() -> io::Result<()> {
    let none = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    setrlimit(Resource::Core, none)?;
    close_the_rest();
    let mut error = std::ptr::null_mut();
    // SAFETY: the profile ends with a zero, and `error` is valid for writing. The
    // message stays in memory, as the process ends on failure.
    let done = unsafe { sandbox_init(PROFILE.as_ptr(), 0, &mut error) };
    match done {
        0 => Ok(()),
        _ => Err(io::ErrorKind::Unsupported.into()),
    }
}

/// A file that the parent forgot to close would stay readable.
fn close_the_rest() {
    // SAFETY: it only reads a limit.
    let most = unsafe { libc::getdtablesize() };
    for file in 3..most.min(65_536) {
        // SAFETY: nothing in this process holds a file above standard error yet.
        unsafe { libc::close(file) };
    }
}
