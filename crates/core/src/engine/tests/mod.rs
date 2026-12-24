mod accounts;
mod adding;
mod changes;
mod drafts;
mod live;
mod outbox;
mod outbox_pins;
mod trouble;

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use barre_net::{Discovered, Login, NetError, SendError, Server};
use tempfile::TempDir;

use super::*;
use crate::protocol::{
    Account, AccountState, MessageId, NewLogin, Notice, Opened, Row, ServerAddress, Servers,
    Settings, ThemeChoice, View,
};
use crate::secrets::MemorySecrets;
use crate::store::{NewStoredAccount, Store, StoredLogin};
use crate::sync::tests::Plain;
use crate::sync::tests::fake::{Fake, raw};

/// Signs in to the mailbox in memory.
#[derive(Clone)]
struct ToFake {
    fake: Fake,
    /// What a sign-in is answered with instead.
    refuse: Arc<Mutex<Option<NetError>>>,
    /// Certificates that were accepted.
    pins: Arc<Mutex<Vec<Option<[u8; 32]>>>>,
    open: Arc<AtomicUsize>,
    /// How many connections the server accepts at a time.
    most: usize,
    users: Arc<Mutex<Vec<String>>>,
    outbox: Arc<Mutex<Outbox>>,
    /// What the internet knows about a domain, and which ones were asked for.
    found: Arc<Mutex<Option<Discovered>>>,
    asked: Arc<Mutex<Vec<String>>>,
}

#[derive(Default)]
struct Outbox {
    /// What the server took, with everybody who gets it.
    sent: Vec<(Vec<String>, Vec<u8>)>,
    /// What it answers instead.
    refuse: Option<SendError>,
    /// It keeps a copy even if the answer gets lost.
    keeps: bool,
    /// How long it takes until it wants the text, and until it answers.
    slow: [Duration; 2],
    users: Vec<String>,
    pins: Vec<Option<[u8; 32]>>,
    /// Servers that were only checked.
    checked: Vec<Server>,
}

/// Counts the connections that are open.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Connect for ToFake {
    type Session = Fake;

    async fn imap(&self, server: Server, login: Login) -> Result<Fake, NetError> {
        self.pins.lock().unwrap().push(server.pinned);
        if let Some(error) = self.refuse.lock().unwrap().clone() {
            return Err(error);
        }
        if self.open.load(Ordering::SeqCst) >= self.most {
            return Err(NetError::Unreachable);
        }
        if let Login::Password { user, .. } = login {
            self.users.lock().unwrap().push(user);
        }
        self.open.fetch_add(1, Ordering::SeqCst);
        Ok(self.fake.counted(Arc::new(Counted(self.open.clone()))))
    }

    async fn smtp(
        &self,
        server: &Server,
        login: &Login,
        from: &str,
        to: &[String],
        raw: &[u8],
        begin: impl Future<Output = bool> + Send,
    ) -> Result<(), SendError> {
        assert_eq!(from, "me@example.com");
        if let Login::Password { user, .. } = login {
            self.outbox.lock().unwrap().users.push(user.clone());
        }
        let refuse = {
            let mut outbox = self.outbox.lock().unwrap();
            outbox.pins.push(server.pinned);
            outbox.refuse.clone()
        };
        // Such an answer comes before the server gets anything.
        if let Some(SendError::Net(NetError::CertificateChanged { .. })) = &refuse {
            return refuse.map_or(Ok(()), Err);
        }
        let [before, after] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(before).await;
        assert!(begin.await);
        tokio::time::sleep(after).await;
        let mut outbox = self.outbox.lock().unwrap();
        if let Some(error) = outbox.refuse.clone() {
            if outbox.keeps {
                self.fake.deliver("Sent", raw.to_vec());
            }
            outbox
                .sent
                .extend((error == SendError::Unsure).then(|| (to.to_vec(), raw.to_vec())));
            return Err(error);
        }
        outbox.sent.push((to.to_vec(), raw.to_vec()));
        Ok(())
    }

    async fn check_smtp(&self, server: &Server, _: &Login) -> Result<(), SendError> {
        let [slow, _] = self.outbox.lock().unwrap().slow;
        tokio::time::sleep(slow).await;
        let mut outbox = self.outbox.lock().unwrap();
        outbox.checked.push(server.clone());
        outbox.refuse.clone().map_or(Ok(()), Err)
    }

    async fn discover(&self, domain: String) -> Option<Discovered> {
        self.asked.lock().unwrap().push(domain);
        self.found.lock().unwrap().clone()
    }
}

struct Setup {
    dir: TempDir,
    secrets: Arc<MemorySecrets>,
    to: ToFake,
}

impl Setup {
    /// One account with a mailbox that holds `count` mails.
    fn new(count: u32) -> Self {
        Self::with_user(count, None)
    }

    /// The incoming server wants another name than the outgoing one.
    fn with_user(count: u32, imap_user: Option<&str>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let (mut store, _) = Store::open_with_keyring(&database(dir.path()), &*secrets).unwrap();
        let server = ServerAddress {
            host: "mail.example.com".into(),
            port: 993,
            start_tls: false,
            user: None,
        };
        let new = NewStoredAccount {
            address: "me@example.com".into(),
            name: "me@example.com".into(),
            servers: Servers {
                imap: ServerAddress {
                    user: imap_user.map(ToOwned::to_owned),
                    ..server.clone()
                },
                smtp: ServerAddress {
                    port: 465,
                    ..server
                },
            },
            login: StoredLogin::Password {
                user: "mia-login".into(),
                password: "invented".into(),
            },
        };
        store.add_account(&new).unwrap();
        let fake = Fake::new();
        for n in 1..=count {
            fake.deliver("INBOX", raw(n));
        }
        Self {
            dir,
            secrets,
            to: ToFake {
                fake,
                refuse: Arc::default(),
                pins: Arc::default(),
                open: Arc::default(),
                most: usize::MAX,
                users: Arc::default(),
                outbox: Arc::default(),
                found: Arc::default(),
                asked: Arc::default(),
            },
        }
    }

    fn start(&self) -> Running {
        self.start_reading_with(Arc::new(Plain::default()))
    }

    fn start_reading_with(&self, reader: Arc<dyn Reader>) -> Running {
        let engine = MailEngine::start_with(
            self.dir.path().into(),
            self.secrets.clone(),
            reader,
            self.to.clone(),
        );
        Running {
            engine: engine.unwrap(),
        }
    }

    fn refuse(&self, error: Option<NetError>) {
        let mut refuse = self
            .to
            .refuse
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *refuse = error;
    }
}

fn database(dir: &Path) -> PathBuf {
    dir.join("mail.db")
}

struct Running {
    engine: MailEngine,
}

impl Running {
    /// Waits for the first event that `wanted` takes.
    fn wait<T>(&self, what: &str, mut wanted: impl FnMut(Event) -> Option<T>) -> T {
        let end = Instant::now() + Duration::from_secs(10);
        while Instant::now() < end {
            match self.engine.events.try_recv() {
                Ok(event) => {
                    if let Some(found) = wanted(event) {
                        return found;
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(2)),
            }
        }
        panic!("no event for: {what}");
    }

    fn rows(&self, count: usize) -> Vec<Row> {
        self.wait("rows", |event| match event {
            Event::Rows(_, rows) if rows.len() == count => Some(rows),
            _ => None,
        })
    }

    fn opened(&self, id: MessageId) -> Opened {
        self.engine.send(Command::Open(id));
        self.wait("an open message", |event| match event {
            Event::Opened(other, opened) if other == id => Some(*opened),
            Event::Notice(Notice::Error(error)) => panic!("{error}"),
            _ => None,
        })
    }

    fn state(&self, wanted: impl Fn(&AccountState) -> bool) -> Account {
        self.wait("a state", |event| match event {
            Event::Accounts(accounts) => accounts.into_iter().find(|one| wanted(&one.state)),
            _ => None,
        })
    }

    fn error(&self) -> String {
        self.wait("an error", |event| match event {
            Event::Notice(Notice::Error(error)) => Some(error),
            _ => None,
        })
    }
}

#[test]
fn a_mailbox_appears_and_a_message_opens() {
    let setup = Setup::new(3);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    let rows = run.rows(3);
    assert_eq!(rows[0].subject, "mail 3");
    let opened = run.opened(rows[1].id);
    assert_eq!(opened.message.text, "Text of 2");
    assert!(!opened.draft && !opened.images_allowed);
    run.engine
        .send(Command::Show(View::Search("mail 1".into())));
    assert_eq!(run.rows(1)[0].subject, "mail 1");
    run.engine.send(Command::Find("mail 2".into()));
    let found = run.wait("found", |event| match event {
        Event::Found(words, rows) => Some((words, rows.len())),
        _ => None,
    });
    assert_eq!(found, ("mail 2".into(), 1));
}

#[test]
fn new_mail_arrives_without_asking() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(1);
    // Two connections: one works, one waits.
    while setup.to.open.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(2));
    }
    setup.to.fake.deliver("INBOX", raw(2));
    let new = run.wait("new mail", |event| match event {
        Event::NewMail(rows) => Some(rows),
        _ => None,
    });
    assert_eq!(new[0].subject, "mail 2");
    run.rows(2);
}

#[test]
fn the_first_mail_of_a_sender_is_marked() {
    let setup = Setup::new(2);
    let run = setup.start();
    let rows = run.rows(2);
    assert!(!run.opened(rows[1].id).known_sender);
    assert!(run.opened(rows[0].id).known_sender);
    run.engine.send(Command::Trust("MIA@example.com".into()));
    let first = run.opened(rows[1].id);
    assert!(first.known_sender && first.images_allowed);
}

#[test]
fn settings_survive_a_restart() {
    let setup = Setup::new(0);
    let settings = |run: &Running| {
        run.wait("settings", |event| match event {
            Event::Settings(settings) => Some(*settings),
            _ => None,
        })
    };
    let changed = Settings {
        theme: ThemeChoice::Dark,
        ..Settings::default()
    };
    {
        let run = setup.start();
        assert_eq!(settings(&run), Settings::default());
        run.engine
            .send(Command::SetSettings(Box::new(changed.clone())));
        assert_eq!(settings(&run), changed);
    }
    assert_eq!(settings(&setup.start()), changed);
}

#[test]
fn dropping_the_engine_ends_every_connection() {
    let setup = Setup::new(3);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(3);
    let start = Instant::now();
    drop(run);
    assert!(start.elapsed() < Duration::from_secs(3));
    assert_eq!(setup.to.open.load(Ordering::SeqCst), 0);
    // The database is free again.
    Store::open_with_keyring(&database(setup.dir.path()), &*setup.secrets).unwrap();
}
