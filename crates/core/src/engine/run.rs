use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_channel::{Receiver, Sender, unbounded};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

use super::account::{Report, Runner};
use super::connect::{Connect, server};
use super::open::MOST_READERS;
use super::restart::keep_running;
use crate::log;
use crate::protocol::{AccountId, AccountState, Command, Event, Notice, Settings, View};
use crate::sandbox::Reader;
use crate::secrets::SecretStore;
use crate::store::{MailFiles, Store};
use crate::sync::{Job, SyncError, Vault, offline_since};

/// Changes that come quickly after each other are shown together.
const PAUSE: Duration = Duration::from_millis(250);

/// The task of an account, and how to ask it for something.
pub(super) struct Running {
    pub task: JoinHandle<()>,
    pub jobs: Sender<Job>,
    /// Tells it apart from the tasks of this account before.
    run: u64,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// Takes one command or report after the other.
pub(super) struct Core<C> {
    pub vault: Arc<Vault>,
    /// The same database again, for the window. A long write of the sync does
    /// not hold up the list.
    pub views: Arc<Vault>,
    pub connect: C,
    pub events: Sender<Event>,
    reports: Sender<Report>,
    heard: Receiver<Report>,
    pub settings: Settings,
    pub view: View,
    pub running: HashMap<AccountId, Running>,
    runs: u64,
    /// Accounts that cannot go on without the user.
    pub problems: HashMap<AccountId, AccountState>,
    offline: HashSet<AccountId>,
    said_offline: bool,
    /// The last trouble that the user heard of.
    trouble: Option<String>,
    /// The message that is being opened. A newer one replaces it.
    pub opening: Option<JoinHandle<()>>,
    pub readers: Arc<Semaphore>,
    /// When to show changes, if there are any.
    refresh_at: Option<Instant>,
    /// How long showing them took the last time.
    effort: Duration,
}

impl<C: Connect> Core<C> {
    /// `None` if the database cannot be opened. The window hears why.
    pub async fn open(
        data: PathBuf,
        secrets: Arc<dyn SecretStore>,
        reader: Arc<dyn Reader>,
        connect: C,
        events: Sender<Event>,
    ) -> Option<Self> {
        let opened = tokio::task::spawn_blocking(move || open(data, &*secrets, reader));
        let opened = opened.await.unwrap_or(Err(SyncError::Stopped));
        let (vault, views, settings) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                log::note(&log::describe(&error));
                let notice = Notice::Error(error.to_string());
                let _ = events.try_send(Event::Notice(notice));
                return None;
            }
        };
        let (reports, heard) = unbounded();
        Some(Self {
            vault,
            views,
            connect,
            events,
            reports,
            heard,
            settings,
            view: View::AllInboxes,
            running: HashMap::new(),
            runs: 0,
            problems: HashMap::new(),
            offline: HashSet::new(),
            said_offline: false,
            trouble: None,
            opening: None,
            readers: Arc::new(Semaphore::new(MOST_READERS)),
            refresh_at: None,
            effort: Duration::ZERO,
        })
    }

    pub async fn run(mut self, orders: Receiver<Command>) {
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        self.refresh().await;
        self.start_all().await;
        self.refresh().await;
        self.clean_up();
        loop {
            let refresh_at = self.refresh_at;
            tokio::select! {
                biased;
                order = orders.recv() => match order {
                    Ok(order) => self.handle(order).await,
                    Err(_) => return,
                },
                () = sleep_until(refresh_at.unwrap_or_else(Instant::now)),
                    if refresh_at.is_some() => self.refresh().await,
                Ok(report) = self.heard.recv() => self.hear(report).await,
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

    async fn refresh(&mut self) {
        let start = Instant::now();
        self.refresh_at = None;
        self.show_accounts().await;
        self.show_rows().await;
        self.effort = start.elapsed();
    }

    async fn hear(&mut self, report: Report) {
        match report {
            Report::Changed => self.refresh_soon(),
            Report::New(new) => self.announce(new).await,
            Report::Online(id) => {
                self.offline.remove(&id);
                self.tell_offline();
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

    pub async fn start_all(&mut self) {
        match self.views.run(|views| Ok(views.store().accounts()?)).await {
            Ok(accounts) => {
                for account in accounts {
                    self.start(account.id).await;
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    /// Starts the task of an account, or starts it again.
    pub async fn start(&mut self, id: AccountId) {
        self.stop(id);
        self.problems.remove(&id);
        let known = self
            .views
            .run(move |views| {
                let store = views.store();
                let mut accounts = store.accounts()?.into_iter();
                let account = accounts.find(|account| account.id == id);
                Ok((account, store.servers(id)?, store.login(id)?))
            })
            .await;
        let (account, servers, login) = match known {
            Ok((Some(account), Some(servers), login)) => (account, servers, login),
            Ok(_) => return,
            Err(error) => return self.fail(&error),
        };
        let Some(login) = login else {
            self.problems.insert(id, AccountState::SignInExpired);
            return;
        };
        let (jobs, orders) = unbounded();
        self.runs += 1;
        let run = self.runs;
        let runner = Runner {
            id,
            run,
            server: server(&servers.imap, &self.settings),
            login: login.into(),
            since: offline_since(account.keep_offline, now()),
            vault: self.vault.clone(),
            connect: self.connect.clone(),
            jobs: orders,
            reports: self.reports.clone(),
        };
        let reports = self.reports.clone();
        let task = tokio::spawn(keep_running(
            move || runner.clone().run(),
            move || {
                log::note("an account task ended unexpectedly, starting it again");
                let _ = reports.try_send(Report::Offline(id, None));
            },
        ));
        self.running.insert(id, Running { task, jobs, run });
    }

    pub fn stop(&mut self, id: AccountId) {
        self.running.remove(&id);
        self.offline.remove(&id);
    }

    /// Something on this computer went wrong.
    pub fn fail(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.say(error);
    }
}

fn open(
    data: PathBuf,
    secrets: &dyn SecretStore,
    reader: Arc<dyn Reader>,
) -> Result<(Arc<Vault>, Arc<Vault>, Settings), SyncError> {
    let database = data.join("mail.db");
    let (store, key) = Store::open_with_keyring(&database, secrets)?;
    let files = || MailFiles::new(data.join("mail"), &key);
    let again = Store::open(&database, &key)?;
    let settings = store.settings()?;
    store.forget_tries()?;
    let vault = Vault::new(store, files()?, reader.clone());
    let views = Vault::new(again, files()?, reader);
    Ok((Arc::new(vault), Arc::new(views), settings))
}

pub(super) fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs().cast_signed())
}
