use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_channel::{Receiver, Sender, unbounded};
use tokio::sync::{Semaphore, watch};
use tokio::task::{AbortHandle, JoinHandle, JoinSet};
use tokio::time::{Instant, sleep, sleep_until, timeout};

use super::add::Checking;
use super::asking::Asking;
use super::changes::Undo;
use super::compose::Writing;
use super::connect::Connect;
use super::faces::Faces;
use super::find::Elsewhere;
use super::open::MOST_READERS;
use super::pages::Canvas;
use super::pictures::MOST_FETCHED;
use super::report::Report;
use super::room::Room;
use super::taken_out::TakenOut;
use super::vaults::Opened;
use crate::log;
use crate::protocol::{
    AccountId, AccountState, Command, Event, MessageId, Notice, PageSize, Settings, View,
};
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
    pub said_offline: bool,
    /// The last trouble that the user heard of.
    pub trouble: Option<String>,
    /// The message in the reader.
    pub open: Option<MessageId>,
    /// The number of the last mail from a file. They count down.
    pub mail_files: i64,
    /// The message that is being opened. A newer one replaces it.
    pub opening: Option<JoinHandle<()>>,
    /// For the pictures of the open message.
    pub room: Arc<Room>,
    /// The page of the open message, if it is designed.
    pub canvas: Arc<Mutex<Option<Arc<Canvas>>>>,
    /// Draws more pages of the documents in the open message.
    pub paging: JoinSet<()>,
    /// Pictures that are being attached are read here.
    pub thumbnails: JoinSet<()>,
    /// The search that waits for the servers.
    pub looking: Option<JoinHandle<()>>,
    /// The look for new mail that the user asked for.
    pub refreshing: Option<JoinHandle<()>>,
    /// What they found the last time.
    pub elsewhere: Option<Elsewhere>,
    pub undo: Option<Undo>,
    pub writing: Writing,
    /// The account that the user is adding.
    pub checking: Option<Checking>,
    pub checks: u64,
    /// What the window knows about mails that were not sent.
    pub failures: Vec<(MessageId, String)>,
    /// The same about mails that wait for their time.
    pub scheduled: Vec<(MessageId, i64)>,
    pub readers: Arc<Semaphore>,
    pub fetchers: Arc<Semaphore>,
    /// The user wants the pictures of the open message.
    pub wanted: watch::Sender<bool>,
    /// The space that the window has for a designed mail.
    pub page_size: watch::Sender<PageSize>,
    pub faces: Faces,
    /// Questions to the AI.
    pub asking: Asking,
    /// Mailing lists that are being left.
    pub leaving: JoinSet<()>,
    /// Looks for senders of newsletters.
    pub listing: Option<JoinHandle<()>>,
    /// Attachments that are open in other programs.
    pub taken_out: Arc<TakenOut>,
    /// Attachments that are being saved or opened.
    pub taking_out: JoinSet<()>,
    /// Reads older messages for the list of files.
    pub filing: JoinSet<()>,
    /// Makes the previews of an older version anew.
    pub renewing: JoinSet<()>,
    /// When to show changes, if there are any.
    refresh_at: Option<Instant>,
    /// How long showing them took the last time.
    effort: Duration,
    /// When to look for snoozed mail that is due, if there is any.
    pub wake_at: Option<Instant>,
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
            taken_out,
        } = opened;
        // Before an account starts and asks for a token.
        connect.use_own_client(&settings.microsoft_client_id);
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
            mail_files: 0,
            opening: None,
            room: Arc::new(Room::new()),
            canvas: Arc::default(),
            paging: JoinSet::new(),
            thumbnails: JoinSet::new(),
            looking: None,
            refreshing: None,
            elsewhere: None,
            undo: None,
            writing: Writing::default(),
            checking: None,
            checks: 0,
            failures: Vec::new(),
            scheduled: Vec::new(),
            readers: Arc::new(Semaphore::new(MOST_READERS)),
            fetchers: Arc::new(Semaphore::new(MOST_FETCHED)),
            wanted: watch::Sender::new(false),
            page_size: watch::Sender::new(PageSize::default()),
            faces: Faces::default(),
            asking: Asking::default(),
            leaving: JoinSet::new(),
            listing: None,
            taken_out,
            taking_out: JoinSet::new(),
            filing: JoinSet::new(),
            renewing: JoinSet::new(),
            refresh_at: None,
            effort: Duration::ZERO,
            wake_at: None,
        }
    }

    /// Works until something else has to happen with the mail as a whole.
    pub async fn run(&mut self, orders: &Receiver<Command>) -> End {
        self.greet().await;
        self.start_all().await;
        // Some may not have started.
        self.show_accounts().await;
        // What fell due while Barre was closed or locked.
        self.wake_due().await;
        self.clean_up();
        self.renew_old_previews();
        loop {
            let (refresh_at, wake_at) = (self.refresh_at, self.wake_at);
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
                () = sleep_until(wake_at.unwrap_or_else(Instant::now)),
                    if wake_at.is_some() => self.wake_due().await,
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
        self.emit(Event::Scheduled(Vec::new()));
        self.scheduled.clear();
        self.said_offline = false;
        self.failures.clear();
        self.tell_offline();
        self.show_accounts().await;
        self.show(self.view.clone()).await;
        self.show_conversation().await;
        self.show_failures().await;
        self.show_scheduled().await;
        self.summarize_new();
    }

    /// Ends every task and closes the database. A mail that is being sent gets
    /// this long. After that, Barre looks for it in the sent folder the next time.
    pub async fn close(mut self, patience: Duration) {
        for task in [
            self.opening.take(),
            self.looking.take(),
            self.refreshing.take(),
        ] {
            task.inspect(JoinHandle::abort);
        }
        let sending = std::mem::take(&mut self.sending);
        let (vault, views) = (Arc::downgrade(&self.vault), Arc::downgrade(&self.views));
        let taken_out = self.taken_out.clone();
        // Fails only while the runtime ends, and the next start empties it too.
        let _ = tokio::task::spawn_blocking(move || taken_out.close()).await;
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
        self.show_scheduled().await;
        self.effort = start.elapsed();
    }

    /// Something on this computer went wrong.
    pub fn fail(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.say(error);
    }
}
