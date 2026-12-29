//! Does the mail work behind the window, on a Tokio runtime of its own.

mod account;
mod accounts;
mod add;
mod ai;
mod answer;
mod asking;
mod attachments;
mod browser;
mod changes;
mod check;
mod commands;
mod compose;
mod connect;
mod faces;
mod file_list;
mod filters;
mod find;
mod followup;
mod hand_over;
mod hear;
mod letter;
mod list_summaries;
mod listen;
mod lists;
mod live;
mod old_previews;
mod open;
mod open_file;
mod outbox;
mod pages;
mod pictures;
mod previews;
mod print;
mod refresh;
mod report;
mod restart;
mod room;
mod rsvp;
mod run;
mod senders;
mod snooze;
mod start;
mod taken_out;
#[cfg(test)]
mod tests;
mod thumbnail;
mod tokens;
mod unsubscribe;
mod vaults;
mod view;

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender, bounded, unbounded};
use tokio::runtime::{Builder, Runtime};

use crate::protocol::{Command, Engine, Event, Service};
use crate::sandbox::{Reader, Worker};
use crate::secrets::SecretStore;
use connect::{Connect, OverTls};
use live::Live;

/// How long the last draft, or a mail that is being sent, may take when the window
/// is closed already.
const LAST_WORK: Duration = Duration::from_secs(5);

/// Where the engine finds what it needs.
pub struct Places {
    /// Holds the database and the messages.
    pub data: PathBuf,
    /// `barre-worker.exe`.
    pub worker: PathBuf,
}

/// Without an engine, for the uninstaller. The error is a sentence.
pub fn delete_all_data(data: &Path, secrets: &dyn SecretStore) -> Result<(), String> {
    vaults::delete_all(data, secrets).map_err(|error| error.to_string())
}

/// The real engine. Dropping it ends every task and closes the database.
pub struct MailEngine {
    commands: Sender<Command>,
    events: Receiver<Event>,
    runtime: Option<Runtime>,
    /// Closed when the last command is done and no mail is on its way.
    done: Receiver<()>,
}

impl MailEngine {
    /// Returns at once. The database is opened behind the window.
    pub fn start(places: Places, secrets: Arc<dyn SecretStore>) -> io::Result<Self> {
        let reader = Arc::new(Worker::new(places.worker));
        Self::start_with(places.data, secrets, reader, OverTls::default())
    }

    fn start_with(
        data: PathBuf,
        secrets: Arc<dyn SecretStore>,
        reader: Arc<dyn Reader>,
        connect: impl Connect,
    ) -> io::Result<Self> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("mail")
            .enable_all()
            .build()?;
        // Unbounded, because neither side may wait for the other. The window
        // sends one command for each action, and the engine puts changes that
        // come quickly after each other into one event.
        let (commands, orders) = unbounded();
        let (events, answers) = unbounded();
        let (busy, done) = bounded(1);
        let live = Live {
            data,
            secrets,
            reader,
            connect,
            events,
            busy,
        };
        runtime.spawn(live.run(orders));
        Ok(Self {
            commands,
            events: answers,
            runtime: Some(runtime),
            done,
        })
    }
}

impl Engine for MailEngine {
    fn send(&self, command: Command) {
        // Fails only if the database could not be opened, and the window shows
        // that already.
        let _ = self.commands.try_send(command);
    }

    fn events(&self) -> Receiver<Event> {
        self.events.clone()
    }

    fn offers(&self, service: Service) -> bool {
        barre_net::OAuthProvider::of(service).is_some()
    }

    fn finish(&self) {
        self.commands.close();
        let end = Instant::now() + LAST_WORK;
        while !self.done.is_closed() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for MailEngine {
    fn drop(&mut self) {
        self.finish();
        if let Some(runtime) = self.runtime.take() {
            // Long enough to finish a write. A worker process that is still
            // reading a mail ends with Barre.
            runtime.shutdown_timeout(Duration::from_secs(2));
        }
    }
}
