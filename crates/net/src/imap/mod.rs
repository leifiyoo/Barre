//! Reads and changes a mailbox on the server.

mod command;
mod folders;
mod login;
mod utf7;

pub use login::connect;

use std::time::Duration;

use async_imap::Session;

use crate::metered::Metered;
use crate::{
    Flags, FolderState, IdleEvent, MailSession, NetError, RemoteFolder, RemoteHeader, TlsStream,
    UidRange,
};
use command::Limit;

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
    /// The open folder.
    folder: FolderState,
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

impl MailSession for ImapSession {
    async fn folders(&mut self) -> Result<Vec<RemoteFolder>, NetError> {
        folders::list(self).await
    }

    async fn select(&mut self, path: &str) -> Result<FolderState, NetError> {
        self.folder = folders::select(self, path).await?;
        Ok(self.folder)
    }
}
