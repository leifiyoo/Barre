//! Tells the server what the user did.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use barre_net::{Flags, MailSession, NetError};
use tokio::time::Instant;

use super::{Changes, Mailbox, Progress, SyncError};
use crate::protocol::{Flag, FolderId, Role};
use crate::store::{Change, FolderPlace, LATER, Waiting};

/// A mail that cannot be read on this computer is looked at again after this.
const TOMORROW: i64 = 24 * 60 * 60;
const UNREADABLE: &str =
    "A mail on this computer cannot be read, so it was not uploaded to the mail server.";

impl<S: MailSession> Mailbox<S> {
    /// Does everything that waits, in order. What the server refuses is as it was
    /// before.
    pub async fn push(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError> {
        self.push_all(progress).await?;
        Ok(self.take_found())
    }

    /// Does it if it is time.
    pub(super) async fn push_due(&mut self, progress: Progress<'_>) -> Result<(), SyncError> {
        match self.push_at {
            Some(at) if at <= Instant::now() => self.push_all(progress).await,
            _ => Ok(()),
        }
    }

    pub(super) async fn push_all(&mut self, progress: Progress<'_>) -> Result<(), SyncError> {
        let account = self.account;
        let mut touched: Vec<FolderPlace> = Vec::new();
        loop {
            let next = move |vault: &super::Vault| Ok(vault.store().next_change(account, now())?);
            let Some(waiting) = self.vault.run(next).await? else {
                break;
            };
            let place = match waiting.change {
                Change::Move(to) => self.place(to).await?,
                Change::Append => Some(waiting.folder.clone()),
                _ => None,
            };
            let done = self.change(&waiting, place.as_ref(), progress).await;
            let (reason, wait) = match done {
                Ok(()) => (None, LATER),
                Err(SyncError::Net(error @ (NetError::Refused(_) | NetError::MailboxFull(_)))) => {
                    (Some(error.to_string()), LATER)
                }
                Err(SyncError::Unreadable) => (Some(UNREADABLE.to_owned()), TOMORROW),
                Err(error) => return Err(error),
            };
            let refusal = reason.is_some();
            let settle = move |vault: &super::Vault| {
                let mut store = vault.store();
                match (refusal, waiting.change) {
                    (false, _) => store.change_done(&waiting)?,
                    // What the user wrote stays here until the server has it.
                    (true, Change::Append) => store.put_off(&waiting, now() + wait)?,
                    (true, _) => store.change_refused(&waiting)?,
                }
                Ok(())
            };
            self.vault.run(settle).await?;
            if let Some(reason) = reason {
                if !self.found.refused.contains(&reason) {
                    self.found.refused.push(reason);
                }
                progress();
            } else if let Some(place) = place
                && !touched.contains(&place)
            {
                touched.push(place);
            }
        }
        // The server says under which number the messages are now.
        for place in touched {
            self.sync_folder(&place, progress).await?;
        }
        let next = move |vault: &super::Vault| Ok(vault.store().next_change_at(account)?);
        let next = self.vault.run(next).await?;
        self.push_at = next.map(|at| {
            let wait = u64::try_from(at - now()).unwrap_or(0).max(1);
            Instant::now() + Duration::from_secs(wait)
        });
        Ok(())
    }

    async fn change(
        &mut self,
        waiting: &Waiting,
        target: Option<&FolderPlace>,
        progress: Progress<'_>,
    ) -> Result<(), SyncError> {
        let mut uids: Vec<u32> = waiting.messages.iter().filter_map(|one| one.uid).collect();
        let mut lost = false;
        if waiting.change != Change::Append {
            // The server may have given all messages other numbers.
            lost = uids.is_empty()
                || match self.reopen(&waiting.folder).await {
                    Err(SyncError::Net(NetError::Gone)) => true,
                    opened => opened.map(|()| false)?,
                };
        }
        if waiting.again || lost {
            self.sync_folder(&waiting.folder, progress).await?;
            let asked = waiting.clone();
            let look = move |vault: &super::Vault| Ok(vault.store().look_again(&asked)?);
            uids = self.vault.run(look).await?;
        }
        if waiting.change == Change::Append {
            if !uids.is_empty() {
                return Ok(());
            }
            return self.append(waiting).await;
        }
        if uids.is_empty() {
            return Ok(());
        }
        self.reopen(&waiting.folder).await?;
        // The connection may have ended after the server did it. Everything here
        // can be done twice. At worst a server without `MOVE` has a second copy.
        let session = &mut self.session;
        let done = match (waiting.change, target) {
            (Change::Flag(flag, on), _) => session.set_flags(&uids, only(flag), on).await,
            (Change::Move(_), Some(target)) => session.move_to(&uids, &target.path).await,
            // The folder went away a moment ago. Nothing is deleted for that.
            (Change::Move(_), None) => Err(NetError::Refused("The folder is gone.".into())),
            (Change::Remove, _) => session.expunge(&uids).await,
            // It was uploaded above.
            (Change::Append, _) => Ok(()),
        };
        match done {
            // Somebody else deleted them.
            Err(NetError::Gone) => Ok(()),
            done => Ok(done?),
        }
    }

    async fn append(&mut self, waiting: &Waiting) -> Result<(), SyncError> {
        let Some(id) = waiting.messages.first().map(|one| one.message) else {
            return Ok(());
        };
        let raw = self
            .vault
            .run(move |vault| vault.files.read(id).map_err(|_| SyncError::Unreadable));
        // A missing file was not appended. Keep the pending draft and let
        // the user know, just as when the file is damaged.
        let raw = raw.await?.ok_or(SyncError::Unreadable)?;
        let flags = Flags {
            seen: true,
            draft: waiting.folder.role == Some(Role::Drafts),
            ..Flags::default()
        };
        let path = &waiting.folder.path;
        Ok(self.session.append(path, &raw, flags).await?)
    }

    async fn place(&mut self, id: FolderId) -> Result<Option<FolderPlace>, SyncError> {
        self.vault
            .run(move |vault| Ok(vault.store().place(id)?))
            .await
    }
}

fn only(flag: Flag) -> Flags {
    let mut flags = Flags::default();
    match flag {
        Flag::Seen => flags.seen = true,
        Flag::Flagged => flags.flagged = true,
        Flag::Answered => flags.answered = true,
    }
    flags
}

pub(crate) fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs().cast_signed())
}
