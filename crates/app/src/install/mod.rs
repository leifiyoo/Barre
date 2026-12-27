//! Linux: puts a downloaded release in place of this Barre, in the way of the
//! package it came in. Windows and macOS have the updater of their installer.

mod linux;
pub use linux::Package;

mod restart;
