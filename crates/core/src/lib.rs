//! Accounts, the encrypted store, secrets, sync and search.

pub mod backup;
mod claude_code;
pub mod engine;
pub mod faces;
mod local_files;
pub mod lock;
pub mod log;
mod logos;
pub mod notify;
pub mod protocol;
pub mod providers;
pub mod sandbox;
pub mod search;
pub mod secrets;
pub mod statistics;
pub mod store;
pub mod sync;
pub mod update;

pub use barre_mime as mime;
pub use secrecy;
