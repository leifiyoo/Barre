use barre_mime::{Message, ParseOptions};
use barre_net::{MailSession, NetError};

use super::{Mailbox, SyncError, Vault};
use crate::protocol::{KeepOffline, MessageId};
use crate::sandbox::WorkerError;
use crate::store::Location;

/// Providers accept at most 50 MB, and the connection stops there too.
pub const LARGEST_BODY: u32 = 50 * 1024 * 1024;
const TOO_LARGE: &str = "This message is larger than 50 MB and cannot be shown.";

impl<S: MailSession> Mailbox<S> {
    /// Fetches the next message that should be here offline. False if there is
    /// none left.
    pub async fn fetch_next_body(&mut self, since: i64) -> Result<bool, SyncError> {
        let account = self.account;
        let next = self
            .vault
            .run(move |vault| {
                let store = vault.store();
                let mut next = store.missing_bodies(account, since, LARGEST_BODY, 1)?;
                Ok(next.pop())
            })
            .await?;
        let Some(next) = next else { return Ok(false) };
        self.fetch_body(&next).await?;
        Ok(true)
    }

    /// Fetches one message and stores it.
    pub async fn fetch_body(&mut self, from: &Location) -> Result<(), SyncError> {
        let id = from.message;
        if from.size > LARGEST_BODY {
            return self.note(id, TOO_LARGE).await;
        }
        if self.open.as_ref() != Some(&from.folder.path) {
            let now = self.select(&from.folder.path).await?;
            let folder = from.folder.id;
            let known = self
                .vault
                .run(move |vault| Ok(vault.store().sync_state(folder)?))
                .await?;
            if known.uid_validity != now.uid_validity {
                // The UID means another message now. The next sync finds out.
                self.open = None;
                return Err(NetError::Gone.into());
            }
        }
        match self.session.body(from.uid).await {
            Ok(raw) => {
                self.vault
                    .run(move |vault| store_body(vault, id, raw))
                    .await
            }
            Err(NetError::Gone) => {
                let (folder, uid) = (from.folder.id, from.uid);
                self.vault
                    .run(move |vault| Ok(vault.store().remove_uids(folder, &[uid])?))
                    .await
            }
            // Its size was a lie. Without this note the sync would fail on it
            // again and again.
            Err(NetError::TooLarge) => {
                self.note(id, TOO_LARGE).await?;
                Err(NetError::TooLarge.into())
            }
            Err(error) => Err(error.into()),
        }
    }

    async fn note(&self, id: MessageId, problem: &'static str) -> Result<(), SyncError> {
        self.vault
            .run(move |vault| Ok(vault.store().set_body_problem(id, problem)?))
            .await
    }
}

/// Writes the message to its file first. If Barre ends in between, it is just
/// fetched again.
fn store_body(vault: &Vault, id: MessageId, raw: Vec<u8>) -> Result<(), SyncError> {
    vault.files.write(id, &raw)?;
    match vault.reader.parse(raw, ParseOptions::default()) {
        Ok(message) => Ok(vault.store().set_body(id, &message)?),
        Err(WorkerError::Start(_)) => Err(SyncError::Worker),
        // A hostile mail can take the full 10 seconds. It gets them once.
        Err(error) => Ok(vault.store().set_body_problem(id, &error.to_string())?),
    }
}

impl Vault {
    /// The stored message as the reader shows it. `None` if it has to be fetched
    /// first. It is read again each time, so a changed setting applies at once.
    pub fn read_body(
        &self,
        id: MessageId,
        options: ParseOptions,
    ) -> Result<Option<Result<Message, WorkerError>>, SyncError> {
        let raw = match self.files.read(id) {
            Ok(raw) => raw,
            // The server still has it.
            Err(crate::store::StoreError::FileDamaged) => None,
            Err(error) => return Err(error.into()),
        };
        let Some(raw) = raw else {
            self.store().forget_body(id)?;
            return Ok(None);
        };
        Ok(Some(self.reader.parse(raw, options)))
    }
}

/// Messages since then are stored on this computer.
pub fn offline_since(keep: KeepOffline, now: i64) -> i64 {
    const DAY: i64 = 24 * 60 * 60;
    match keep {
        KeepOffline::Month => now - 31 * DAY,
        KeepOffline::Year => now - 366 * DAY,
        KeepOffline::Everything => i64::MIN,
    }
}
