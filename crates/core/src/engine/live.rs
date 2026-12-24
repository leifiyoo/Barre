//! Opens the mail, closes it when the user wants that, and opens it again.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use secrecy::SecretString;

use super::connect::Connect;
use super::run::{Core, End};
use super::vaults::{self, vaults};
use crate::lock::{self, UnlockError};
use crate::log;
use crate::protocol::{Command, Event, NotAdded, Notice};
use crate::sandbox::Reader;
use crate::secrets::{SecretError, SecretStore};
use crate::store::{DbKey, StoreError};
use crate::sync::SyncError;
use crate::sync::changes::now;

const NOT_OPEN: &str = "The mail on this computer cannot be opened.";

const LOCKED: &str = "Barre is locked.";
/// How long a mail that is being sent may keep the database open after locking.
const LAST_MAIL: Duration = Duration::from_secs(60);

enum State<C> {
    Open(Box<Core<C>>),
    Locked,
    /// The database could not be opened. The window heard why.
    Broken,
}

/// What opens the mail again.
enum Way {
    Unlock(SecretString),
    Again,
    DeleteAll,
}

/// What stays the same while the mail is closed and opened again.
pub(super) struct Live<C> {
    pub data: PathBuf,
    pub secrets: Arc<dyn SecretStore>,
    pub reader: Arc<dyn Reader>,
    pub connect: C,
    pub events: Sender<Event>,
    /// Held by everything that has to end before Barre does.
    pub busy: Sender<()>,
}

impl<C: Connect> Live<C> {
    /// Runs until the window is gone.
    pub async fn run(self, orders: Receiver<Command>) {
        let mut state = self.open(None).await;
        loop {
            state = match state {
                State::Open(mut core) => match core.run(&orders).await {
                    End::Quit => {
                        core.taken_out.close();
                        return;
                    }
                    End::Lock => {
                        // The window must not wait for a mail on its way.
                        self.emit(Event::Locked);
                        core.close(LAST_MAIL).await;
                        State::Locked
                    }
                    End::DeleteAll => {
                        core.close(Duration::ZERO).await;
                        self.start_over().await
                    }
                },
                State::Locked => match self.wait(&orders, LOCKED).await {
                    Some(Way::Unlock(given)) => self.unlock(given).await,
                    Some(Way::DeleteAll) => self.start_over().await,
                    Some(Way::Again) => State::Locked,
                    None => return,
                },
                State::Broken => match self.wait(&orders, NOT_OPEN).await {
                    Some(Way::DeleteAll) => self.start_over().await,
                    Some(Way::Again) => self.open(None).await,
                    // The window locked before it heard that nothing is open.
                    Some(Way::Unlock(given)) => self.unlock(given).await,
                    None => return,
                },
            }
        }
    }

    /// `key` is there if the user just unlocked it.
    async fn open(&self, key: Option<DbKey>) -> State<C> {
        let (data, secrets) = (self.data.clone(), self.secrets.clone());
        let reader = self.reader.clone();
        let opened = tokio::task::spawn_blocking(move || vaults(data, &*secrets, reader, key));
        match opened.await.unwrap_or(Err(SyncError::Stopped)) {
            Ok(opened) => State::Open(Box::new(Core::new(
                opened,
                self.secrets.clone(),
                self.connect.clone(),
                self.events.clone(),
                self.busy.clone(),
            ))),
            Err(SyncError::Store(StoreError::Secret(SecretError::Locked))) => {
                self.emit(Event::Locked);
                State::Locked
            }
            Err(error) => {
                self.cannot_open(&error);
                State::Broken
            }
        }
    }

    /// Until something opens the mail again. `None` if the window is gone.
    async fn wait(&self, orders: &Receiver<Command>, why: &str) -> Option<Way> {
        loop {
            match orders.recv().await.ok()? {
                Command::Unlock(given) => return Some(Way::Unlock(given)),
                Command::DeleteAllData => return Some(Way::DeleteAll),
                Command::OpenAgain => return Some(Way::Again),
                other => self.turn_down(&other, why),
            }
        }
    }

    async fn unlock(&self, given: SecretString) -> State<C> {
        let secrets = self.secrets.clone();
        let work = move || lock::unlock(&*secrets, &given, now());
        let (wait, checked) = match tokio::task::spawn_blocking(work).await {
            Ok(Ok(key)) => {
                // First, or the window would drop what comes next.
                self.emit(Event::Unlocked);
                return self.open(Some(key)).await;
            }
            Ok(Err(UnlockError::Wrong(wait))) => (wait, true),
            Ok(Err(UnlockError::TooSoon(wait))) => (wait, false),
            Ok(Err(UnlockError::Secret(error))) => {
                return self.cannot_unlock(&StoreError::from(error).into());
            }
            Err(_) => return self.cannot_unlock(&SyncError::Stopped),
        };
        self.emit(Event::Notice(Notice::UnlockFailed { wait, checked }));
        State::Locked
    }

    /// The window waits for the answer to these.
    fn turn_down(&self, order: &Command, reason: &str) {
        let reason = reason.to_owned();
        let notice = match order {
            Command::Send(ticket, _) => Notice::NotSent {
                ticket: *ticket,
                reason,
            },
            Command::SaveDraft(mail) => match mail.writing {
                Some(ticket) => Notice::NotSaved { ticket, reason },
                None => return,
            },
            Command::AddAccount(_) | Command::SignIn(..) => {
                Notice::NotAdded(NotAdded::Reason(reason))
            }
            _ => return,
        };
        self.emit(Event::Notice(notice));
    }

    fn cannot_unlock(&self, error: &SyncError) -> State<C> {
        log::note(&log::describe(error));
        self.emit(Event::Notice(Notice::CannotUnlock(error.to_string())));
        State::Locked
    }

    async fn start_over(&self) -> State<C> {
        // First, or the window would lose the reason if this fails.
        self.emit(Event::StartedOver);
        let (data, secrets) = (self.data.clone(), self.secrets.clone());
        let deleted = tokio::task::spawn_blocking(move || vaults::delete_all(&data, &*secrets));
        match deleted.await.unwrap_or(Err(SyncError::Stopped)) {
            Ok(()) => self.open(None).await,
            Err(error) => {
                self.cannot_open(&error);
                State::Broken
            }
        }
    }

    fn cannot_open(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.emit(Event::CannotOpen(error.to_string()));
    }

    fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }
}
