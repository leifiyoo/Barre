//! Reads and changes a mailbox on the server.

mod command;
mod login;

pub use login::connect;

use async_imap::Session;

use crate::TlsStream;
use crate::metered::Metered;

type Stream = Metered<TlsStream>;

/// What the server can do beyond the basics.
#[derive(Debug, Clone, Copy, Default)]
struct Abilities {
    moves: bool,
    uidplus: bool,
    condstore: bool,
    idle: bool,
    gmail: bool,
}

pub struct ImapSession {
    session: Session<Stream>,
    abilities: Abilities,
    /// A command did not come to its end. What arrives next belongs to it, so
    /// the connection cannot be used any more.
    broken: bool,
}

/// Shows nothing: the buffers below hold mail.
impl std::fmt::Debug for ImapSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImapSession").finish_non_exhaustive()
    }
}
