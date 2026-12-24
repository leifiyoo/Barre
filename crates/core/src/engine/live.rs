//! Opens the mail, closes it when the user wants that, and opens it again.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};

use super::connect::Connect;
use super::run::{Core, End};
use super::vaults::{self, vaults};
use crate::log;
use crate::protocol::{Command, Event, Notice};
use crate::sandbox::Reader;
use crate::secrets::SecretStore;
use crate::sync::SyncError;

const NOT_OPEN: &str = "The mail on this computer cannot be opened.";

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
        let mut open = self.open().await;
        loop {
            let end = match &mut open {
                Some(core) => core.run(&orders).await,
                None => self.wait(&orders).await,
            };
            match end {
                End::Quit => return,
                End::DeleteAll => {
                    if let Some(core) = open.take() {
                        core.close(Duration::ZERO).await;
                    }
                    open = self.start_over().await;
                }
            }
        }
    }

    /// `None` if the database cannot be opened. The window hears why.
    async fn open(&self) -> Option<Core<C>> {
        let (data, secrets) = (self.data.clone(), self.secrets.clone());
        let reader = self.reader.clone();
        let opened = tokio::task::spawn_blocking(move || vaults(data, &*secrets, reader));
        match opened.await.unwrap_or(Err(SyncError::Stopped)) {
            Ok(opened) => Some(Core::new(
                opened,
                self.connect.clone(),
                self.events.clone(),
                self.busy.clone(),
            )),
            Err(error) => {
                self.fail(&error);
                None
            }
        }
    }

    /// Without the database, starting over is all that is left.
    async fn wait(&self, orders: &Receiver<Command>) -> End {
        while let Ok(order) = orders.recv().await {
            match order {
                Command::DeleteAllData => return End::DeleteAll,
                other => self.turn_down(&other, NOT_OPEN),
            }
        }
        End::Quit
    }

    /// The window holds on to a mail until it hears what became of it.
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
            _ => return,
        };
        self.emit(Event::Notice(notice));
    }

    async fn start_over(&self) -> Option<Core<C>> {
        let (data, secrets) = (self.data.clone(), self.secrets.clone());
        let deleted = tokio::task::spawn_blocking(move || vaults::delete_all(&data, &*secrets));
        match deleted.await.unwrap_or(Err(SyncError::Stopped)) {
            Ok(()) => self.open().await,
            Err(error) => {
                self.fail(&error);
                None
            }
        }
    }

    fn fail(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.emit(Event::Notice(Notice::Error(error.to_string())));
    }

    fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }
}
