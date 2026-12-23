mod accounts;
mod trouble;

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use barre_net::{Login, NetError, Server};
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
}

struct Setup {
    dir: TempDir,
    secrets: Arc<MemorySecrets>,
    to: ToFake,
}

impl Setup {
    /// One account with a mailbox that holds `count` mails.
    fn new(count: u32) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let (mut store, _) = Store::open_with_keyring(&database(dir.path()), &*secrets).unwrap();
        let server = ServerAddress {
            host: "mail.example.com".into(),
            port: 993,
            start_tls: false,
        };
        let new = NewStoredAccount {
            address: "me@example.com".into(),
            servers: Servers {
                imap: server.clone(),
                smtp: server,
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
fn stored_mail_opens_without_a_connection() {
    let setup = Setup::new(2);
    let id = {
        let run = setup.start();
        // The preview comes from the stored text.
        run.wait("a preview", |event| match event {
            Event::Rows(_, rows)
                if rows.len() == 2 && rows.iter().all(|r| !r.preview.is_empty()) =>
            {
                Some(rows[0].id)
            }
            _ => None,
        })
    };
    setup.refuse(Some(NetError::Unreachable));
    let run = setup.start();
    run.rows(2);
    run.wait("offline", |event| {
        matches!(event, Event::Notice(Notice::Offline)).then_some(())
    });
    assert_eq!(run.opened(id).message.text, "Text of 2");
    // The next try gets through.
    setup.refuse(None);
    run.wait("online", |event| {
        matches!(event, Event::Notice(Notice::Online)).then_some(())
    });
}

#[test]
fn a_message_that_is_not_here_says_so_offline() {
    let setup = Setup::new(1);
    setup.to.fake.lock().drop_on = Some("body".into());
    let run = setup.start();
    let id = run.rows(1)[0].id;
    setup.refuse(Some(NetError::Unreachable));
    run.engine.send(Command::Open(id));
    assert!(run.error().contains("not on this computer"));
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

#[test]
fn a_database_that_cannot_be_opened_is_explained() {
    let setup = Setup::new(0);
    std::fs::write(database(setup.dir.path()), "not a database".repeat(500)).unwrap();
    let _ = std::fs::remove_file(setup.dir.path().join("mail.db-wal"));
    let error = setup.start().error();
    assert!(error.contains("cannot be read"), "{error}");
}

/// Such as a virus scanner that blocks it, or a full disk elsewhere.
#[test]
fn trouble_on_this_computer_is_said_once() {
    let setup = Setup::new(1);
    let missing = setup.dir.path().join("no-such-worker.exe");
    let run = setup.start_reading_with(Arc::new(Worker::new(missing)));
    assert!(run.error().contains("process that reads messages"));
    // It tries again after a second and after two.
    let end = Instant::now() + Duration::from_millis(3_500);
    while Instant::now() < end {
        if let Ok(Event::Notice(Notice::Error(error))) = run.engine.events.try_recv() {
            panic!("again: {error}");
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}
