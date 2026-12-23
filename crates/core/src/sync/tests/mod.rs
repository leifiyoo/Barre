mod bodies;
pub(crate) mod fake;
mod moves;

use std::sync::atomic::{AtomicUsize, Ordering};

use barre_mime::{Bitmap, Message, ParseOptions, parse};
use barre_net::Flags;
use tempfile::TempDir;

use super::*;
use crate::protocol::{KeepOffline, Row, View};
use crate::sandbox::WorkerError;
use crate::store::{DbKey, NewStoredAccount, StoredLogin};
use fake::{Fake, raw};

const NOW: i64 = 1_800_000_000;

/// Reads without a sandbox. The mails here are our own.
#[derive(Default)]
pub(crate) struct Plain {
    asked: AtomicUsize,
    /// So many times it fails first.
    fail: AtomicUsize,
}

impl Reader for Plain {
    fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        let less = |left: usize| left.checked_sub(1);
        let failed = self
            .fail
            .try_update(Ordering::Relaxed, Ordering::Relaxed, less);
        if failed.is_ok() {
            return Err(WorkerError::TooSlow);
        }
        if raw.windows(7).any(|part| part == b"Explode") {
            return Err(WorkerError::TooSlow);
        }
        Ok(parse(&raw, &options)?)
    }

    fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError> {
        Ok(barre_mime::attachment(&raw, part)?)
    }

    fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        Ok(barre_mime::decode_image(&bytes)?)
    }
}

struct Setup {
    _dir: TempDir,
    fake: Fake,
    vault: Arc<Vault>,
    reader: Arc<Plain>,
    account: AccountId,
}

impl Setup {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let key = DbKey::from_bytes(&[1; 32]);
        let mut store = Store::open(&dir.path().join("mail.db"), &key).unwrap();
        let server = crate::protocol::ServerAddress {
            host: "mail.example.com".into(),
            port: 993,
            start_tls: false,
        };
        let new = NewStoredAccount {
            address: "me@example.com".into(),
            servers: crate::protocol::Servers {
                imap: server.clone(),
                smtp: server,
            },
            login: StoredLogin::Password {
                user: "me@example.com".into(),
                password: "invented".into(),
            },
        };
        let account = store.add_account(&new).unwrap();
        let files = MailFiles::new(dir.path().join("mail"), &key).unwrap();
        let reader = Arc::new(Plain::default());
        Self {
            vault: Arc::new(Vault::new(store, files, reader.clone())),
            reader,
            fake: Fake::new(),
            account,
            _dir: dir,
        }
    }

    fn mailbox(&self) -> Mailbox<Fake> {
        self.mailbox_with(async_channel::unbounded().1)
    }

    fn mailbox_with(&self, jobs: Receiver<Job>) -> Mailbox<Fake> {
        Mailbox::new(self.fake.clone(), self.account, self.vault.clone(), jobs)
    }

    fn rows(&self) -> Vec<Row> {
        let store = self.vault.store();
        store.rows(&View::AllInboxes, 10_000, 0).unwrap()
    }

    fn subjects(&self) -> Vec<String> {
        self.rows().into_iter().map(|row| row.subject).collect()
    }
}

fn nothing() {}

#[tokio::test]
async fn the_first_sync_shows_the_newest_first() {
    let setup = Setup::new();
    for n in 1..=450 {
        setup.fake.deliver("INBOX", raw(n));
    }
    let seen = Mutex::new(Vec::new());
    let progress = || seen.lock().unwrap().push(setup.rows().len());
    setup.mailbox().sync_all(&progress).await.unwrap();
    assert_eq!(setup.subjects()[0], "mail 450");
    let mut steps = seen.into_inner().unwrap();
    steps.dedup();
    assert_eq!(steps, [0, 200, 400, 450]);
    let log = setup.fake.lock().log.clone();
    assert_eq!(
        log[2..5],
        ["headers 251..450", "headers 51..250", "headers 1..50"]
    );
}

#[tokio::test]
async fn an_interrupted_sync_goes_on_where_it_stopped() {
    let setup = Setup::new();
    for n in 1..=450 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.fake.lock().drop_on = Some("headers 51..".into());
    let error = setup.mailbox().sync_all(&nothing).await.unwrap_err();
    assert!(matches!(error, SyncError::Net(NetError::Unreachable)));
    assert_eq!(setup.rows().len(), 200);
    setup.fake.lock().drop_on = None;
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.rows().len(), 450);
    assert_eq!(setup.reader.asked.load(Ordering::Relaxed), 450);
}

#[tokio::test]
async fn new_deleted_and_flagged_messages_are_applied() {
    for condstore in [true, false] {
        let setup = Setup::new();
        setup.fake.lock().condstore = condstore;
        for n in 1..=5 {
            setup.fake.deliver("INBOX", raw(n));
        }
        let mut mailbox = setup.mailbox();
        assert_eq!(mailbox.sync_all(&nothing).await.unwrap().new.len(), 5);
        assert_eq!(mailbox.sync_all(&nothing).await.unwrap().new, []);
        setup.fake.deliver("INBOX", raw(6));
        let seen = Flags {
            seen: true,
            ..Flags::default()
        };
        setup.fake.flag("INBOX", 4, seen);
        let inbox = |fake: &Fake, uid| {
            let mut server = fake.lock();
            server.folders.get_mut("INBOX").unwrap().mails.remove(&uid)
        };
        inbox(&setup.fake, 2).unwrap();
        let changes = mailbox.sync_all(&nothing).await.unwrap();
        assert_eq!((changes.any, changes.new.len()), (true, 1));
        let subjects = setup.subjects();
        assert_eq!(subjects, ["mail 6", "mail 5", "mail 4", "mail 3", "mail 1"]);
        let unread: Vec<_> = setup.rows().iter().map(|row| row.unread).collect();
        assert_eq!(unread, [true, true, false, true, true]);
    }
}

#[tokio::test]
async fn condstore_asks_only_for_changes() {
    let setup = Setup::new();
    setup.fake.lock().condstore = true;
    for n in 1..=5 {
        setup.fake.deliver("INBOX", raw(n));
    }
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    mailbox.sync_all(&nothing).await.unwrap();
    assert_eq!(setup.fake.asked("flags"), 0);
    setup.fake.flag("INBOX", 1, Flags::default());
    mailbox.sync_all(&nothing).await.unwrap();
    assert_eq!(setup.fake.asked("flags 1:* since Some(5)"), 1);
    assert_eq!(setup.fake.asked("headers"), 1);
    assert_eq!(setup.fake.asked("uids"), 2);
}

#[tokio::test]
async fn a_new_uid_validity_reads_the_folder_again() {
    let setup = Setup::new();
    for n in 1..=3 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let ids: Vec<_> = setup.rows().iter().map(|row| row.id).collect();
    {
        let mut server = setup.fake.lock();
        let inbox = server.folders.get_mut("INBOX").unwrap();
        inbox.validity = 2;
        // The same numbers for other messages.
        let mails = std::mem::take(&mut inbox.mails);
        let mails = mails.into_iter().map(|(uid, mail)| (4 - uid, mail));
        inbox.mails = mails.collect();
    }
    let changes = setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(changes.new, []);
    assert_eq!(setup.subjects(), ["mail 3", "mail 2", "mail 1"]);
    // Known messages stay what they are, with everything stored for them.
    let after: Vec<_> = setup.rows().iter().map(|row| row.id).collect();
    assert_eq!(after, ids);
}

#[tokio::test]
async fn a_moved_message_keeps_its_place_in_the_store() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    let mail = setup
        .fake
        .lock()
        .folders
        .get_mut("INBOX")
        .unwrap()
        .mails
        .remove(&1);
    // Servers keep the time of arrival when they move a message.
    let mail = mail.unwrap();
    setup.fake.deliver("Archive", mail.raw);
    {
        let mut server = setup.fake.lock();
        let archive = server.folders.get_mut("Archive").unwrap();
        archive.mails.get_mut(&1).unwrap().received = mail.received;
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.rows(), []);
    let location = setup.vault.store().location(id).unwrap().unwrap();
    assert_eq!(location.folder.path, "Archive");
    assert_eq!(setup.reader.asked.load(Ordering::Relaxed), 1);
}

#[tokio::test]
async fn drafts_without_an_id_are_not_mixed_up() {
    let setup = Setup::new();
    for _ in 0..2 {
        setup
            .fake
            .deliver("INBOX", b"Subject: Draft\r\n\r\n".to_vec());
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.rows().len(), 2);
}

#[tokio::test]
async fn a_refused_folder_does_not_stop_the_others() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.fake.deliver("Archive", raw(2));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    setup.fake.lock().refuse = Some("select Archive".into());
    setup.fake.deliver("INBOX", raw(3));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.subjects(), ["mail 3", "mail 1"]);
    assert_eq!(setup.vault.store().find("mail 2").unwrap().len(), 1);
}

/// The first sync of a large mailbox takes minutes.
#[tokio::test]
async fn an_opened_message_does_not_wait_for_the_sync() {
    let setup = Setup::new();
    for n in 1..=450 {
        setup.fake.deliver("INBOX", raw(n));
    }
    let (send, jobs) = async_channel::unbounded();
    let (done, answer) = tokio::sync::oneshot::channel();
    let first = Mutex::new(Some(done));
    let progress = || {
        let Some(row) = setup.rows().into_iter().next() else {
            return;
        };
        if let Some(done) = first.lock().unwrap().take() {
            send.try_send(Job::Fetch(row.id, done)).unwrap();
        }
    };
    let mut mailbox = setup.mailbox_with(jobs);
    mailbox.sync_all(&progress).await.unwrap();
    assert_eq!(answer.await, Ok(()));
    let log = setup.fake.lock().log.clone();
    assert_eq!(log[3], "body INBOX 450");
    assert_eq!(setup.rows().len(), 450);
}

/// All of them in one answer could be larger than what is accepted, and then
/// the folder would never be read again.
#[tokio::test]
async fn many_new_messages_come_in_batches_too() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    for n in 2..=402 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.rows().len(), 402);
    assert_eq!(setup.fake.asked("headers 2:*"), 0);
    assert_eq!(setup.fake.asked("headers 203..402"), 1);
}

/// A sender can send the same headers twice with another text.
#[tokio::test]
async fn a_twin_that_arrived_at_another_time_is_a_message_of_its_own() {
    let setup = Setup::new();
    setup.fake.deliver("Archive", raw(9));
    setup.fake.deliver("INBOX", raw(1));
    setup.fake.deliver("INBOX", raw(9));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.vault.store().find("mail 9").unwrap().len(), 2);
}

#[tokio::test]
async fn without_a_time_of_arrival_nothing_is_taken_for_the_same() {
    let setup = Setup::new();
    for path in ["INBOX", "Archive"] {
        setup.fake.deliver(path, raw(9));
        let mut server = setup.fake.lock();
        let folder = server.folders.get_mut(path).unwrap();
        folder.mails.get_mut(&1).unwrap().received = 0;
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.vault.store().find("mail 9").unwrap().len(), 2);
}

#[tokio::test]
async fn a_worker_that_fails_once_costs_nothing() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.reader.fail.store(1, Ordering::Relaxed);
    setup.mailbox().sync_all(&nothing).await.unwrap();
    assert_eq!(setup.subjects(), ["mail 1"]);
}
