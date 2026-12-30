//! Calls into the system. No other crate has `unsafe` code.
//!
//! Each module has one file for Windows and one for Linux and macOS, which lies
//! in `unix/`. Both offer the same names. What is missing there says so.

#[cfg_attr(unix, path = "unix/autostart.rs")]
pub mod autostart;
#[cfg_attr(unix, path = "unix/badge.rs")]
pub mod badge;
#[cfg_attr(unix, path = "unix/capture.rs")]
pub mod capture;
#[cfg_attr(unix, path = "unix/contrast.rs")]
pub mod contrast;
#[cfg_attr(unix, path = "unix/idle.rs")]
pub mod idle;
#[cfg_attr(unix, path = "unix/instance.rs")]
pub mod instance;
#[cfg_attr(unix, path = "unix/mail_app.rs")]
pub mod mail_app;
#[cfg_attr(unix, path = "unix/notify.rs")]
pub mod notify;
/// The other systems have no print dialog that Barre could use.
#[cfg(windows)]
pub mod print;
#[cfg(any(windows, test))]
mod print_rows;
#[cfg_attr(unix, path = "unix/process.rs")]
pub mod process;
#[cfg_attr(unix, path = "unix/sandbox.rs")]
pub mod sandbox;
#[cfg_attr(unix, path = "unix/session.rs")]
pub mod session;
#[cfg_attr(unix, path = "unix/spelling.rs")]
pub mod spelling;
#[cfg_attr(unix, path = "unix/tray.rs")]
pub mod tray;
#[cfg(any(windows, target_os = "macos", test))]
mod utf16;
#[cfg_attr(unix, path = "unix/window.rs")]
pub mod window;
