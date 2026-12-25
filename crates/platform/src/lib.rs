//! Calls into Windows. No other crate has `unsafe` code.
#![cfg(windows)]

pub mod autostart;
pub mod badge;
pub mod capture;
pub mod contrast;
pub mod idle;
pub mod instance;
pub mod mail_app;
pub mod notify;
pub mod print;
pub mod process;
pub mod sandbox;
pub mod session;
pub mod spelling;
pub mod tray;
pub mod window;
