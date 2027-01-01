//! Reads and changes a mailbox on the server.

mod change;
mod command;
mod fetch;
mod folders;
mod idle;
mod login;
mod manage;
mod search;
mod shape;
mod uids;
mod utf7;

pub(crate) use command::reason;
pub use login::connect;
pub(crate) use login::{oauth_answer, plain_answer};
pub(crate) use shape::of_refused;

use std::time::Duration;

use async_imap::Session;

use crate::metered::Metered;
use crate::{
    BodyPart, Flags, FolderState, IdleEvent, MailSession, NetError, RemoteFolder, RemoteHeader,
    SearchFor, TlsStream, UidRange,
};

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
    /// The server said that nothing is in it.
    empty: bool,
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

    async fn create_folder(&mut self, name: &str) -> Result<(), NetError> {
        manage::create(self, name).await
    }

    async fn rename_folder(&mut self, path: &str, name: &str) -> Result<String, NetError> {
        manage::rename(self, path, name).await
    }

    async fn delete_folder(&mut self, path: &str) -> Result<(), NetError> {
        manage::delete(self, path).await
    }

    async fn select(&mut self, path: &str) -> Result<FolderState, NetError> {
        self.folder = folders::select(self, path).await?;
        Ok(self.folder)
    }

    async fn uids(&mut self) -> Result<Vec<u32>, NetError> {
        uids::all(self).await
    }

    async fn headers(&mut self, uids: UidRange) -> Result<Vec<RemoteHeader>, NetError> {
        fetch::headers(self, &uids).await
    }

    async fn flags(
        &mut self,
        uids: UidRange,
        changed_since: Option<u64>,
    ) -> Result<Vec<(u32, Flags)>, NetError> {
        fetch::flags(self, &uids, changed_since).await
    }

    async fn body_part(&mut self, uid: u32, start: u32, length: u32) -> Result<BodyPart, NetError> {
        fetch::body_part(self, uid, start, length).await
    }

    async fn set_flags(&mut self, uids: &[u32], flags: Flags, on: bool) -> Result<(), NetError> {
        change::set_flags(self, uids, flags, on).await
    }

    async fn move_to(&mut self, uids: &[u32], path: &str) -> Result<(), NetError> {
        change::move_to(self, uids, path).await
    }

    async fn expunge(&mut self, uids: &[u32]) -> Result<(), NetError> {
        change::expunge(self, uids).await
    }

    async fn append(&mut self, path: &str, raw: &[u8], flags: Flags) -> Result<(), NetError> {
        change::append(self, path, raw, flags).await
    }

    async fn idle(&mut self, timeout: Duration) -> Result<IdleEvent, NetError> {
        idle::wait(self, timeout).await
    }

    async fn search(&mut self, wanted: &SearchFor) -> Result<Vec<u32>, NetError> {
        search::search(self, wanted).await
    }
}
