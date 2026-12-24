use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender, unbounded};
use tokio::sync::Semaphore;
use tokio::task::{AbortHandle, JoinHandle};
use tokio::time::{Instant, sleep, sleep_until, timeout};

use super::add::Checking;
use super::changes::Undo;
use super::compose::Writing;
use super::connect::Connect;
use super::find::Elsewhere;
use super::open::MOST_READERS;
use super::report::Report;
use super::vaults::Opened;
use crate::log;
use crate::protocol::{AccountId, AccountState, Command, Event, MessageId, Notice, Settings, View};
use crate::secrets::SecretStore;
use crate::store::DbKey;
use crate::sync::{Job, SyncError, Vault};

/// Changes that come quickly after each other are shown together.
const PAUSE: Duration = Duration::from_millis(250);
/// For what cannot be stopped in the middle, such as reading a file.
const LAST_READ: Duration = Duration::from_secs(10);

/// The task of an account, and how to ask it for something.
pub(super) struct Running {
    pub task: JoinHandle<()>,
    pub jobs: Sender<Job>,
    /// Closing it ends the task that sends, once it is done with a mail.
    pub outbox: Sender<()>,
    /// Tells it apart from the tasks of this account before.
    pub run: u64,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Why `Core::run` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum End {
    /// The window is gone.
    Quit,
    Lock,
    DeleteAll,
}

/// Takes one command or report after the other.
pub(super) struct Core<C> {
    pub vault: Arc<Vault>,
    /// The same database again, for the window. A long write of the sync does
    /// not hold up the list.
    pub views: Arc<Vault>,
    pub key: Arc<DbKey>,
    pub secrets: Arc<dyn SecretStore>,
    pub connect: C,
    pub events: Sender<Event>,
    pub reports: Sender<Report>,
    /// Held by everything that has to end before Barre does.
    pub busy: Sender<()>,
    heard: Receiver<Report>,
    pub settings: Settings,
    pub view: View,
    pub running: HashMap<AccountId, Running>,
    pub runs: u64,
    /// Everything that sends, also from accounts that were stopped since.
    pub sending: Vec<AbortHandle>,
    /// Accounts that cannot go on without the user.
    pub problems: HashMap<AccountId, AccountState>,
    pub offline: HashSet<AccountId>,
    said_offline: bool,
    /// The last trouble that the user heard of.
    trouble: Option<String>,
    /// The message in the reader.
    pub open: Option<MessageId>,
    /// The message that is being opened. A newer one replaces it.
    pub opening: Option<JoinHandle<()>>,
    /// The search that waits for the servers.
    pub looking: Option<JoinHandle<()>>,
    /// What they found the last time.
    pub elsewhere: Option<Elsewhere>,
    pub undo: Option<Undo>,
    pub writing: Writing,
    /// The account that the user is adding.
    pub checking: Option<Checking>,
    pub checks: u64,
    /// What the window knows about mails that were not sent.
    pub failures: Vec<(MessageId, String)>,
    pub readers: Arc<Semaphore>,
    /// When to show changes, if there are any.
    refresh_at: Option<Instant>,
    /// How long showing them took the last time.
    effort: Duration,
}

impl<C: Connect> Core<C> {
    pub fn new(
        opened: Opened,
        secrets: Arc<dyn SecretStore>,
        connect: C,
        events: Sender<Event>,
        busy: Sender<()>,
    ) -> Self {
        let (reports, heard) = unbounded();
        let Opened {
            vault,
            views,
            settings,
            key,
        } = opened;
        Self {
            vault,
            views,
            key,
            secrets,
            connect,
            events,
            reports,
            busy,
            heard,
            settings,
            view: View::AllInboxes,
            running: HashMap::new(),
            runs: 0,
            sending: Vec::new(),
            problems: HashMap::new(),
            offline: HashSet::new(),
            said_offline: false,
            trouble: None,
            open: None,
            opening: None,
            looking: None,
            elsewhere: None,
            undo: None,
            writing: Writing::default(),
            checking: None,
            checks: 0,
            failures: Vec::new(),
            readers: Arc::new(Semaphore::new(MOST_READERS)),
            refresh_at: None,
            effort: Duration::ZERO,
        }
    }

    /// Works until something else has to happen with the mail as a whole.
    pub async fn run(&mut self, orders: &Receiver<Command>) -> End {
        self.greet().await;
        self.start_all().await;
        self.refresh().await;
        self.clean_up();
        loop {
            let refresh_at = self.refresh_at;
            tokio::select! {
                biased;
                order = orders.recv() => match order {
                    // Without a passphrase, nothing could open it again.
                    Ok(Command::Lock) if self.settings.app_lock => return End::Lock,
                    // The window has forgotten everything already.
                    Ok(Command::Lock) => {
                        self.emit(Event::Unlocked);
                        self.greet().await;
                    }
                    Ok(Command::DeleteAllData) => return End::DeleteAll,
                    Ok(order) => self.handle(order).await,
                    Err(_) => return End::Quit,
                },
                () = sleep_until(refresh_at.unwrap_or_else(Instant::now)),
                    if refresh_at.is_some() => self.refresh().await,
                Ok(report) = self.heard.recv() => self.hear(report).await,
            }
        }
    }

    /// Tells the window everything. Only changes are reported from then on.
    async fn greet(&mut self) {
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        // The window may know something from before it was locked.
        self.emit(Event::Notice(Notice::Online));
        self.emit(Event::Failures(Vec::new()));
        self.said_offline = false;
        self.failures.clear();
        self.tell_offline();
        self.refresh().await;
    }

    /// Ends every task and closes the database. A mail that is being sent gets
    /// this long. After that, Barre looks for it in the sent folder the next time.
    pub async fn close(mut self, patience: Duration) {
        for task in [self.opening.take(), self.looking.take()] {
            task.inspect(JoinHandle::abort);
        }
        let sending = std::mem::take(&mut self.sending);
        let (vault, views) = (Arc::downgrade(&self.vault), Arc::downgrade(&self.views));
        drop(self);
        let closed = async || {
            while vault.strong_count() + views.strong_count() > 0 {
                sleep(Duration::from_millis(5)).await;
            }
        };
        if timeout(patience, closed()).await.is_err() {
            for task in sending {
                task.abort();
            }
            if timeout(LAST_READ, closed()).await.is_err() {
                log::note("the database was still in use while closing it");
            }
        }
    }

    /// Not before the first list is shown: with many files it takes a while.
    fn clean_up(&self) {
        let views = self.views.clone();
        // It ends by itself, or with the runtime.
        drop(tokio::task::spawn_blocking(move || {
            if let Err(error) = views.sweep_files() {
                log::note(&log::describe(&error.into()));
            }
        }));
    }

    pub fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }

    pub fn say(&self, sentence: impl ToString) {
        self.emit(Event::Notice(Notice::Error(sentence.to_string())));
    }

    /// Shows changes soon. A list of 100,000 messages takes a moment to build,
    /// so the pause grows with it.
    pub fn refresh_soon(&mut self) {
        let pause = PAUSE.max(self.effort * 5);
        self.refresh_at
            .get_or_insert_with(|| Instant::now() + pause);
    }

    pub async fn refresh(&mut self) {
        let start = Instant::now();
        self.refresh_at = None;
        self.show_accounts().await;
        self.show_rows().await;
        self.show_conversation().await;
        self.show_failures().await;
        self.effort = start.elapsed();
    }

    async fn hear(&mut self, report: Report) {
        match report {
            Report::Changed => self.refresh_soon(),
            Report::New(new) => self.announce(new).await,
            Report::Refused(reason) => self.say(reason),
            Report::Checked(number, found) => self.checked(number, *found).await,
            Report::Searched(answer) => self.searched(answer).await,
            Report::Online(id) => {
                self.offline.remove(&id);
                self.tell_offline();
                self.send_waiting(id).await;
            }
            Report::Offline(id, reason) => {
                // Said once, not after each try.
                if self.offline.insert(id)
                    && let Some(reason) = reason
                {
                    self.say(reason);
                }
                self.tell_offline();
            }
            Report::Trouble(sentence) => {
                // Said once, not after each try.
                if self.trouble.as_ref() != Some(&sentence) {
                    self.say(&sentence);
                    self.trouble = Some(sentence);
                }
            }
            // It can come late, from before the user signed in again.
            Report::Stopped(id, run, _)
                if self.running.get(&id).is_none_or(|one| one.run != run) => {}
            Report::Stopped(id, _, state) => {
                self.running.remove(&id);
                self.offline.remove(&id);
                self.problems.insert(id, state);
                self.tell_offline();
                self.refresh_soon();
            }
        }
    }

    /// What waited for the network goes out now.
    async fn send_waiting(&self, id: AccountId) {
        let back = self
            .views
            .run(move |views| Ok(views.store().network_back(id)?));
        match back.await {
            Ok(()) => self.wake_outboxes(),
            Err(error) => self.fail(&error),
        }
    }

    /// Offline is when no account gets through. One broken server is not.
    pub fn tell_offline(&mut self) {
        let all =
            !self.running.is_empty() && self.running.keys().all(|id| self.offline.contains(id));
        if all != self.said_offline {
            self.said_offline = all;
            self.emit(Event::Notice(match all {
                true => Notice::Offline,
                false => Notice::Online,
            }));
        }
    }

    /// Something on this computer went wrong.
    pub fn fail(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.say(error);
    }
}
