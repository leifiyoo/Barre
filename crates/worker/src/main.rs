//! The process that reads mail from strangers. Barre starts it in a sandbox,
//! see `docs/security.md`.

// The sandbox has no access to a console.
#![windows_subsystem = "windows"]

use std::io::{stdin, stdout};
use std::process::ExitCode;
use std::thread;

/// Deeply nested mails need more than the 1 MB that Windows gives.
const STACK: usize = 16 * 1024 * 1024;

fn main() -> ExitCode {
    // Before anything is read. Windows locks the process in from outside.
    #[cfg(unix)]
    if barre_platform::sandbox::confine().is_err() {
        return ExitCode::FAILURE;
    }
    let work = || barre_worker::serve(stdin().lock(), stdout().lock());
    let worker = thread::Builder::new().stack_size(STACK).spawn(work);
    match worker.map(thread::JoinHandle::join) {
        Ok(Ok(Ok(()))) => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
