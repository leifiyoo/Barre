//! Calls into Windows. No other crate has `unsafe` code.
#![cfg(windows)]

pub mod idle;
pub mod instance;
pub mod mail_app;
pub mod notify;
pub mod sandbox;
pub mod session;
