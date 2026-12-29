//! An engine with invented mail. It needs no network and no files.

mod access;
mod ai;
mod designs;
mod engine;
mod files;
mod fixtures;
mod lists;
mod mails;
mod moving;
mod outgoing;
mod painter;
#[cfg(test)]
mod tests;
mod together;
mod tricky;
mod view;
mod world;

pub use designs::SHOP;
pub use engine::DemoEngine;

/// A situation to look at, chosen with `--state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DemoState {
    #[default]
    Normal,
    FirstSync,
    Empty,
    NoResults,
    Offline,
    SignInExpired,
    /// This build has no sign-in for the service of an account.
    NotOffered,
    /// Nobody answers in the browser.
    BrowserOpen,
    CertificateChanged,
    SendFailed,
    MailboxFull,
    /// The stored mail cannot be read.
    CannotOpen,
    /// A newer version is there.
    Update,
    /// The question about anonymous statistics.
    Statistics,
    /// 100,000 messages, to check the speed of the list.
    Many,
}

impl DemoState {
    pub const ALL: [(&str, Self); 15] = [
        ("normal", Self::Normal),
        ("first-sync", Self::FirstSync),
        ("empty", Self::Empty),
        ("no-results", Self::NoResults),
        ("offline", Self::Offline),
        ("sign-in-expired", Self::SignInExpired),
        ("not-offered", Self::NotOffered),
        ("browser-open", Self::BrowserOpen),
        ("certificate-changed", Self::CertificateChanged),
        ("send-failed", Self::SendFailed),
        ("mailbox-full", Self::MailboxFull),
        ("cannot-open", Self::CannotOpen),
        ("update", Self::Update),
        ("statistics", Self::Statistics),
        ("many", Self::Many),
    ];
}
