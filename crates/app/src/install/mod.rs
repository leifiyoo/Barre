//! Puts a downloaded release in place of this Barre, in the way of the package it
//! came in.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::Package;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::Package;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::Package;

#[cfg(unix)]
mod restart;
