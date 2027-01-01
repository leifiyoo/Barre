mod accounts;
mod adding;
mod asking;
// They read the mark that Windows keeps beside a file.
#[cfg(windows)]
mod attachments;
mod browser;
mod changes;
mod conversations;
mod damage;
mod drafts;
mod faces;
mod filters;
mod find;
mod followup;
mod leaks;
mod live;
mod mail_file;
mod mail_web;
mod network;
mod outbox;
mod outbox_pins;
mod pages;
mod passwords;
mod planned;
mod rsvp;
mod signed;
mod snooze;
mod speed;
mod summaries;
mod to_fake;
mod trouble;

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use barre_net::{Discovered, Login, NetError, SendError, Server};
use tempfile::TempDir;
use to_fake::ToFake;

use super::*;
use crate::protocol::{
    Account, AccountState, MessageId, NewLogin, Notice, Opened, Row, ServerAddress, Servers,
    Settings, ThemeChoice, View,
};
use crate::secrets::MemorySecrets;
use crate::store::{NewStoredAccount, Store, StoredLogin};
use crate::sync::tests::Plain;
use crate::sync::tests::fake::{Fake, raw};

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

    /// An account at a provider that says what it found out about senders.
    fn at_gmail(count: u32) -> Self {
        Self::with_server(count, None, "imap.gmail.com")
    }

    /// The incoming server wants another name than the outgoing one.
    fn with_user(count: u32, imap_user: Option<&str>) -> Self {
        Self::with_server(count, imap_user, "mail.example.com")
    }

    fn with_server(count: u32, imap_user: Option<&str>, host: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let (mut store, _) = Store::open_with_keyring(&database(dir.path()), &*secrets).unwrap();
        let server = ServerAddress {
            host: host.into(),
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
        Self {
            dir,
            secrets,
            to: ToFake::with_mail(count),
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
    fn wait<T>(&self, what: &str, wanted: impl FnMut(Event) -> Option<T>) -> T {
        self.wait_up_to(Duration::from_secs(10), what, wanted)
    }

    /// For work that takes seconds even when nothing else runs.
    fn wait_up_to<T>(
        &self,
        longest: Duration,
        what: &str,
        mut wanted: impl FnMut(Event) -> Option<T>,
    ) -> T {
        let end = Instant::now() + longest;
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
            Event::Notice(Notice::NotOpened { reason, .. }) => panic!("{reason}"),
            _ => None,
        })
    }

    fn state(&self, wanted: impl Fn(&AccountState) -> bool) -> Account {
        self.wait("a state", |event| match event {
            Event::Accounts(accounts) => accounts.into_iter().find(|one| wanted(&one.state)),
            _ => None,
        })
    }

    /// Why a message did not open.
    fn not_opened(&self) -> String {
        self.wait("a message that did not open", |event| match event {
            Event::Notice(Notice::NotOpened { reason, .. }) => Some(reason),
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
        Event::NewMail(new) => Some(new),
        _ => None,
    });
    // It is read before it is announced, so the start of its text is there.
    assert_eq!((new.len(), new[0].text.as_str()), (1, "mail 2"));
    assert_eq!(new[0].detail, "Text of 2");
    let rows = run.rows(2);
    assert_eq!(
        (new[0].open, rows[0].subject.as_str()),
        (Some(rows[0].id), "mail 2")
    );
}

/// As iCloud does now and then.
#[test]
fn new_mail_is_found_even_if_the_server_does_not_tell() {
    let setup = Setup::new(1);
    setup.to.fake.lock().mute = true;
    let run = setup.start();
    run.rows(1);
    while setup.to.open.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(2));
    }
    // What the second connection looks for when it starts is over.
    std::thread::sleep(Duration::from_millis(500));
    setup.to.fake.deliver("INBOX", raw(2));
    run.wait("new mail", |event| {
        matches!(event, Event::NewMail(_)).then_some(())
    });
    run.rows(2);
}

#[test]
fn a_refresh_shows_new_mail_and_says_when_it_is_done() {
    let setup = Setup::new(1);
    setup.to.fake.lock().mute = true;
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(1);
    setup.to.fake.deliver("INBOX", raw(2));
    run.engine.send(Command::Refresh);
    let mut shown = 0;
    run.wait("the end", |event| {
        if let Event::Rows(_, rows) = &event {
            shown = rows.len();
        }
        matches!(event, Event::Refreshed).then_some(())
    });
    assert_eq!(shown, 2);
}

#[test]
fn a_refresh_without_a_connection_ends_and_names_the_account() {
    let setup = Setup::new(1);
    setup.refuse(Some(NetError::Unreachable));
    let run = setup.start();
    run.engine.send(Command::Refresh);
    assert_eq!(run.error(), "No connection to me@example.com.");
    run.wait("the end", |event| {
        matches!(event, Event::Refreshed).then_some(())
    });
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
fn the_files_of_all_mail_are_listed() {
    let setup = Setup::new(1);
    let mail = "Message-ID: <plan@x>\r\nFrom: mia@example.com\r\nTo: me@example.com\r\n\
        Subject: plan\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\n\
        Content-Type: text/plain\r\n\r\nHi\r\n--b\r\nContent-Type: application/pdf\r\n\
        Content-Disposition: attachment; filename=\"plan.pdf\"\r\n\r\nPDF\r\n--b--\r\n";
    setup.to.fake.deliver("INBOX", mail.as_bytes().to_vec());
    let run = setup.start();
    run.rows(2);
    run.engine.send(Command::Show(View::Attachments));
    let files = run.wait("files", |event| match event {
        Event::Attachments(files) if !files.is_empty() => Some(files),
        _ => None,
    });
    assert_eq!(
        (files[0].name.as_str(), files[0].subject.as_str()),
        ("plan.pdf", "plan")
    );
}
