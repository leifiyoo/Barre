//! Keeps the local copy of a mailbox like the one on the server.

mod bodies;
pub(crate) mod changes;
mod flags;
mod folder;
mod headers;
mod jobs;
mod manage;
mod schedule;
mod search;
#[cfg(test)]
pub(crate) mod tests;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_channel::Receiver;
use barre_net::{FolderState, MailSession, NetError};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::oneshot;
use tokio::time::Instant;

use crate::protocol::{AccountId, MessageId, Role};
use crate::sandbox::Reader;
use crate::store::{FolderPlace, MailFiles, Store, StoreError};

use bodies::Background;
pub(crate) use bodies::checks_of;
pub use bodies::{LARGEST_BODY, offline_since};
pub(crate) use changes::now;
pub use jobs::Job;
pub use schedule::Backoff;

#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Net(#[from] NetError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("Barre could not start the process that reads messages.")]
    Worker,
    /// The file of a mail that should be uploaded.
    #[error("A stored message cannot be read.")]
    Unreadable,
    #[error("Barre stopped in the middle of this.")]
    Stopped,
}

const UNSURE: &str =
    "The connection was lost at the last moment. Barre cannot tell whether this mail was sent.";

/// Everything on this computer that a sync works with.
pub struct Vault {
    store: Mutex<Store>,
    pub files: MailFiles,
    pub reader: Arc<dyn Reader>,
    /// The last mail that was opened from a file. It is only in memory.
    outside: Mutex<Option<(MessageId, Vec<u8>)>>,
}

impl Vault {
    pub fn new(store: Store, files: MailFiles, reader: Arc<dyn Reader>) -> Self {
        Self {
            store: Mutex::new(store),
            files,
            reader,
            outside: Mutex::default(),
        }
    }

    pub fn keep_outside(&self, id: MessageId, raw: Vec<u8>) {
        *self.outside.lock().unwrap_or_else(PoisonError::into_inner) = Some((id, raw));
    }

    /// The whole mail, if it is on this computer.
    pub fn raw(&self, id: MessageId) -> Result<Option<Vec<u8>>, StoreError> {
        if !id.is_file() {
            return self.files.read(id);
        }
        let outside = self.outside.lock().unwrap_or_else(PoisonError::into_inner);
        let found = outside.as_ref().filter(|(known, _)| *known == id);
        Ok(found.map(|(_, raw)| raw.clone()))
    }

    /// A panic elsewhere cannot leave a half done step: SQLite takes it back.
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Deletes files without a message. The store is free in between, so this
    /// can run while the window shows mail.
    pub fn sweep_files(&self) -> Result<(), StoreError> {
        let stuck = self.files.sweep(|id| self.store().has_message(id))?;
        if stuck > 0 {
            crate::log::note(&format!("{stuck} old files could not be deleted"));
        }
        Ok(())
    }

    /// Runs something that blocks beside the network tasks.
    pub async fn run<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Self) -> Result<T, SyncError> + Send + 'static,
    ) -> Result<T, SyncError> {
        let vault = self.clone();
        let start = Instant::now();
        let done = tokio::task::spawn_blocking(move || work(&vault)).await;
        // Who waits for this, the window or a sync, shows nothing meanwhile.
        if let Some(sentence) = slow(start.elapsed()) {
            crate::log::note(&sentence);
        }
        done.map_err(|_| SyncError::Stopped)?
    }
}

/// What the log says about work that took long enough to be felt.
fn slow(took: Duration) -> Option<String> {
    let seconds = took.as_secs();
    (seconds >= 2).then(|| format!("waited {seconds} s for the mail database"))
}

#[cfg(test)]
mod slow_tests {
    use super::*;

    #[test]
    fn only_a_wait_that_is_felt_is_noted() {
        assert_eq!(slow(Duration::from_millis(1_900)), None);
        let noted = slow(Duration::from_secs(24)).unwrap_or_default();
        assert_eq!(noted, "waited 24 s for the mail database");
    }
}

/// What a step changed on this computer.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub any: bool,
    /// Messages in the inbox that the account did not have before.
    pub new: Vec<MessageId>,
    /// Why the server refused something that the user did.
    pub refused: Vec<String>,
}

/// Hears about every batch, so the list fills while a sync is running.
pub type Progress<'a> = &'a (dyn Fn() + Send + Sync);

/// One signed-in connection and what it is used for.
pub struct Mailbox<S> {
    session: S,
    account: AccountId,
    vault: Arc<Vault>,
    /// The folder that is open on the server.
    open: Option<String>,
    /// What the user waits for. It goes before everything else.
    jobs: Receiver<Job>,
    /// Folders whose flags were all compared since the connection was made.
    compared: Vec<String>,
    background: Background,
    /// When to tell the server what the user did, if there is anything.
    push_at: Option<Instant>,
    /// What nobody was told yet. The mail is stored by then, so if the
    /// connection ends, the next one would not call it new.
    found: Changes,
    /// Whoever waits for the next look at the inbox.
    waiting: Vec<oneshot::Sender<()>>,
    /// The inbox as the server described it at the last sync.
    inbox_seen: Option<FolderState>,
}

impl<S: MailSession> Mailbox<S> {
    pub fn new(session: S, account: AccountId, vault: Arc<Vault>, jobs: Receiver<Job>) -> Self {
        Self {
            session,
            account,
            vault,
            open: None,
            jobs,
            compared: Vec::new(),
            background: Background::default(),
            // Something can wait from the last time.
            push_at: Some(Instant::now()),
            found: Changes::default(),
            waiting: Vec::new(),
            inbox_seen: None,
        }
    }

    /// What was found since the last time. Also after an error.
    pub fn take_found(&mut self) -> Changes {
        std::mem::take(&mut self.found)
    }

    pub fn push_at(&self) -> Option<Instant> {
        self.push_at
    }

    pub fn session(&mut self) -> &mut S {
        &mut self.session
    }

    /// Compares all folders. Only after that a message that is in none of them
    /// is really gone: it could have moved into one that was read earlier.
    pub async fn sync_all(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError> {
        let (account, folders) = (self.account, self.session.folders().await?);
        let (places, mut unsure) = self
            .vault
            .run(move |vault| {
                let mut store = vault.store();
                store.set_folders(account, &folders)?;
                Ok((store.places(account)?, store.unsure(account)?))
            })
            .await?;
        progress();
        let mut whole = true;
        let places = in_order(places);
        let inbox = places
            .iter()
            .find(|place| place.role == Some(Role::Inbox))
            .cloned();
        // What the user switches to has its newest mail before all the older mail
        // of the folders before it.
        for place in places.iter().filter(|place| is_often_opened(place.role)) {
            self.serve_jobs(progress).await?;
            match self.first_look(place, progress).await {
                Ok(()) | Err(SyncError::Net(NetError::Refused(_))) => {}
                Err(error) => return Err(error),
            }
        }
        for place in places {
            self.serve_jobs(progress).await?;
            // The user asked while the other folders were compared.
            if place.role != Some(Role::Inbox)
                && !self.waiting.is_empty()
                && let Some(inbox) = &inbox
            {
                self.sync_folder(inbox, progress).await?;
                self.answer_waiting();
            }
            // New mail first. A change can break the connection.
            if place.role != Some(Role::Inbox) {
                self.push_due(progress).await?;
            }
            match self.sync_folder(&place, progress).await {
                Ok(()) if place.role == Some(Role::Inbox) => self.answer_waiting(),
                Ok(()) => {}
                // A folder that the server does not let us read is no reason
                // to miss the others.
                Err(SyncError::Net(NetError::Refused(_))) => whole = false,
                Err(error) => return Err(error),
            }
            // Whatever happens to the other folders, the copy would be here.
            if place.role == Some(Role::Sent) {
                self.settle(std::mem::take(&mut unsure)).await?;
            }
        }
        self.settle(unsure).await?;
        self.push_due(progress).await?;
        self.vault
            .run(move |vault| {
                let mut store = vault.store();
                if whole {
                    for gone in store.sweep_messages(account)? {
                        vault.files.remove(gone);
                    }
                }
                Ok(store.set_synced(account)?)
            })
            .await?;
        Ok(self.take_found())
    }

    fn answer_waiting(&mut self) {
        for one in self.waiting.drain(..) {
            // Fails if nobody waits any more.
            let _ = one.send(());
        }
    }

    /// Finds out what became of mails that may have been sent.
    async fn settle(&mut self, mails: Vec<MessageId>) -> Result<(), SyncError> {
        let settle = move |vault: &Vault| {
            let mut store = vault.store();
            for id in mails {
                store.settle(id, UNSURE)?;
            }
            Ok(())
        };
        self.vault.run(settle).await
    }

    /// Fetches what arrived in the inbox.
    pub async fn sync_inbox(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError> {
        if let Some(inbox) = self.inbox().await? {
            self.sync_folder(&inbox, progress).await?;
            self.answer_waiting();
        }
        Ok(self.take_found())
    }

    /// Like `sync_inbox`, but cheap enough to repeat every few seconds: one
    /// command, unless the server describes the inbox differently. Flags that
    /// changed elsewhere do not show on a server without `CONDSTORE`.
    pub async fn glance_inbox(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError> {
        if let Some(inbox) = self.inbox().await? {
            let now = self.select(&inbox.path).await?;
            if self.inbox_seen != Some(now) {
                self.sync_folder(&inbox, progress).await?;
            }
        }
        Ok(self.take_found())
    }

    async fn inbox(&mut self) -> Result<Option<FolderPlace>, SyncError> {
        let account = self.account;
        let places = self
            .vault
            .run(move |vault| Ok(vault.store().places(account)?))
            .await?;
        let mut places = places.into_iter();
        Ok(places.find(|place| place.role == Some(Role::Inbox)))
    }

    async fn select(&mut self, path: &str) -> Result<FolderState, SyncError> {
        self.open = None;
        let state = self.session.select(path).await?;
        self.open = Some(path.to_owned());
        Ok(state)
    }
}

fn is_often_opened(role: Option<Role>) -> bool {
    matches!(
        role,
        Some(Role::Inbox | Role::Sent | Role::Drafts | Role::Archive)
    )
}

/// The inbox is what the user waits for. The sent folder tells who is known.
/// What is in the others is often in "All mail" as well.
fn in_order(mut places: Vec<FolderPlace>) -> Vec<FolderPlace> {
    places.sort_by_key(|place| match place.role {
        Some(Role::Inbox) => 0,
        Some(Role::Sent) => 1,
        Some(Role::Drafts) => 2,
        Some(Role::Archive) => 3,
        None | Some(Role::Flagged) => 4,
        Some(Role::All) => 5,
        Some(Role::Trash) => 6,
        Some(Role::Spam) => 7,
    });
    places
}
