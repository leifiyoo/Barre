//! A database that is damaged, and a Barre that ends in the middle of its work.

use std::fs;
use std::process::{Command as Program, Stdio};

use super::*;
use crate::engine::vaults::vaults;
use crate::store::{BodyState, MailFiles};

/// Tells the program that this test starts where to work, and with which key.
const FOLDER: &str = "BARRE_TEST_FOLDER";
const KEY: &str = "BARRE_TEST_KEY";
const MAILS: u32 = 400;

impl Running {
    pub(super) fn cannot_open(&self) -> String {
        self.wait("a reason", |event| match event {
            Event::CannotOpen(reason) => Some(reason),
            _ => None,
        })
    }
}

/// Bytes that are no database page, from `start` to `end` of the file in
/// percent.
fn spoil(setup: &Setup, start: usize, end: usize) {
    let file = database(setup.dir.path());
    let mut bytes = fs::read(&file).unwrap();
    let whole = bytes.len();
    bytes[whole * start / 100..whole * end / 100].fill(7);
    fs::write(&file, bytes).unwrap();
}

/// Such as while a backup is being put back.
#[test]
fn a_damaged_database_is_named_and_can_be_tried_again() {
    let setup = Setup::new(3);
    let run = setup.start();
    run.rows(3);
    drop(run);
    let file = database(setup.dir.path());
    let good = fs::read(&file).unwrap();
    spoil(&setup, 0, 100);
    let run = setup.start();
    assert!(run.cannot_open().contains("damaged"));
    run.engine.send(Command::OpenAgain);
    assert!(run.cannot_open().contains("damaged"));
    fs::write(&file, good).unwrap();
    run.engine.send(Command::OpenAgain);
    run.rows(3);
}

/// The page that says why has a way out. A window without accounts has none.
#[test]
fn mail_that_opens_has_accounts_to_show() {
    let setup = Setup::new(0);
    let folder = setup.dir.path();
    let file = database(folder);
    let good = fs::read(&file).unwrap();
    let mut opened = 0;
    for page in 0..good.len() / 4096 {
        let mut bytes = good.clone();
        bytes[page * 4096..][..4096].fill(7);
        fs::write(&file, bytes).unwrap();
        let reader = Arc::new(Plain::default());
        if let Ok(mail) = vaults(folder.into(), &*setup.secrets, reader, None) {
            opened += 1;
            let store = mail.views.store();
            let folders = |account: &Account| store.folders(account.id);
            let read = store.accounts().and_then(|all| folders(&all[0]));
            assert!(read.is_ok(), "page {page}");
        }
    }
    assert!(opened > 0);
}

/// Opening reads only the first pages.
#[test]
fn damage_that_shows_up_later_comes_with_a_way_out() {
    let setup = Setup::new(MAILS);
    let run = setup.start();
    run.rows(MAILS as usize);
    drop(run);
    spoil(&setup, 60, 100);
    let run = setup.start();
    let sentence = run.wait("a way out", |event| match event {
        Event::CannotOpen(reason) | Event::Notice(Notice::Error(reason)) => Some(reason),
        _ => None,
    });
    assert!(sentence.contains("damaged"), "{sentence}");
    assert!(sentence.contains("Delete all data"), "{sentence}");
    run.engine.send(Command::DeleteAllData);
    run.wait("an empty Barre", |event| match event {
        Event::Accounts(accounts) => accounts.is_empty().then_some(()),
        _ => None,
    });
}

/// Not a test of its own: the program that the next test ends.
#[test]
#[ignore = "started by the next test"]
fn work_until_ended() {
    let folder = std::env::var(FOLDER).unwrap();
    let secrets = MemorySecrets::default();
    let key = std::env::var(KEY).unwrap();
    let key: Vec<u8> = key.split(' ').map(|byte| byte.parse().unwrap()).collect();
    secrets.set("database-key", &key).unwrap();
    let engine = MailEngine::start_with(
        folder.into(),
        Arc::new(secrets),
        Arc::new(Plain::default()),
        ToFake::with_mail(MAILS),
    );
    let _engine = engine.unwrap();
    std::thread::sleep(Duration::from_secs(30));
}

#[test]
fn a_sync_that_is_ended_leaves_nothing_half_done() {
    let setup = Setup::new(MAILS);
    let key = setup.secrets.get("database-key").unwrap().unwrap();
    let key: Vec<_> = key.iter().map(ToString::to_string).collect();
    let files = || {
        let shards = fs::read_dir(setup.dir.path().join("mail"));
        let shards = shards.into_iter().flatten().flatten();
        shards.flat_map(|shard| fs::read_dir(shard.path())).count()
    };
    let mut before = 0;
    for _ in 0..4 {
        let program = std::env::current_exe().unwrap();
        let test = "engine::tests::damage::work_until_ended";
        let mut program = Program::new(program)
            .args([test, "--exact", "--ignored"])
            .env(FOLDER, setup.dir.path())
            .env(KEY, key.join(" "))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let end = Instant::now() + Duration::from_secs(20);
        // In the middle of the work, wherever that is.
        while files() < before + 40 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
        program.kill().unwrap();
        program.wait().unwrap();
        assert!(files() > before, "it did nothing");
        before = files();

        let file = database(setup.dir.path());
        let (store, key) = Store::open_with_keyring(&file, &*setup.secrets).unwrap();
        assert!(store.is_whole());
        let mails = MailFiles::new(setup.dir.path().join("mail"), &key).unwrap();
        for row in store.rows(&View::AllInboxes, usize::MAX >> 1, 0).unwrap() {
            if store.body_state(row.id).unwrap() == BodyState::Stored {
                assert!(mails.read(row.id).unwrap().is_some());
            }
        }
    }
    assert!(before < MAILS as usize, "it was done already");
    let run = setup.start();
    let longest = Duration::from_secs(60);
    run.wait_up_to(longest, "all mail with its text", |event| match event {
        Event::Rows(_, rows) => (rows.len() == MAILS as usize
            && rows.iter().all(|row| !row.preview.is_empty()))
        .then_some(()),
        _ => None,
    });
}
