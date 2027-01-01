mod accounts;
mod actions;
mod attachments;
mod followup;
mod lists;
pub(crate) mod messages;
mod outgoing;
mod people;
mod search;
mod snooze;
mod speed;
mod summaries;

use std::path::PathBuf;
use std::sync::Barrier;
use std::time::{Duration, Instant};
use std::{fs, thread};

use tempfile::TempDir;

use super::*;
use crate::protocol::View;
use crate::secrets::{MemorySecrets, SecretError, SecretStore};

const MARKER: &str = "the-meeting-is-in-room-17";

fn place() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mail.db");
    (dir, path)
}

fn key(byte: u8) -> DbKey {
    DbKey::from_bytes(&[byte; 32])
}

impl Store {
    /// For filling a large mailbox: does not wait for the disk.
    pub(crate) fn hurry(&self) {
        self.db.execute_batch("PRAGMA synchronous = OFF").unwrap();
    }

    /// Simulates a write failure when the outbox dates a scheduled message.
    pub(crate) fn reject_date_changes(&self) {
        self.db
            .execute_batch(
                "CREATE TRIGGER reject_dates BEFORE UPDATE OF date ON message BEGIN
                SELECT RAISE(ABORT, 'test write failure'); END",
            )
            .unwrap();
    }

    /// Nothing in the file is damaged, neither for SQLite nor for SQLCipher.
    pub(crate) fn is_whole(&self) -> bool {
        let answer: String = self
            .db
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        let mut pages = self.db.prepare("PRAGMA cipher_integrity_check").unwrap();
        answer == "ok" && !pages.exists([]).unwrap()
    }
}

fn write_marker(store: &Store) {
    store
        .db
        .execute_batch("CREATE TABLE notes(text TEXT NOT NULL)")
        .unwrap();
    store
        .db
        .execute("INSERT INTO notes VALUES (?1)", [MARKER])
        .unwrap();
}

fn read_marker(store: &Store) -> String {
    store
        .db
        .query_row("SELECT text FROM notes", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn reopens_with_the_same_key() {
    let (_dir, path) = place();
    write_marker(&Store::open(&path, &key(1)).unwrap());
    assert_eq!(read_marker(&Store::open(&path, &key(1)).unwrap()), MARKER);
}

#[test]
fn wrong_key_is_not_readable() {
    let (_dir, path) = place();
    write_marker(&Store::open(&path, &key(1)).unwrap());
    let before = fs::read(&path).unwrap();
    assert!(matches!(
        Store::open(&path, &key(2)),
        Err(StoreError::NotReadable)
    ));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn foreign_file_is_not_readable_and_kept() {
    let (_dir, path) = place();
    let foreign = "This is a shopping list. ".repeat(400);
    fs::write(&path, &foreign).unwrap();
    assert!(matches!(
        Store::open(&path, &key(1)),
        Err(StoreError::NotReadable)
    ));
    assert_eq!(fs::read_to_string(&path).unwrap(), foreign);
}

#[test]
fn content_is_not_on_disk_in_clear() {
    let (dir, path) = place();
    let store = Store::open(&path, &key(1)).unwrap();
    write_marker(&store);
    let mut checked = 0;
    // Check while it is open, so the write-ahead log is covered too.
    for entry in fs::read_dir(dir.path()).unwrap() {
        let file = entry.unwrap().path();
        if file.extension().is_some_and(|ending| ending == "db-shm") {
            // Locked by SQLite. It holds page numbers, never content.
            continue;
        }
        let bytes = fs::read(&file).unwrap();
        for needle in [MARKER.as_bytes(), b"SQLite format 3", b"notes"] {
            assert!(!bytes.windows(needle.len()).any(|part| part == needle));
        }
        checked += 1;
    }
    assert!(checked >= 3, "expected the database, its log and the lock");
}

#[test]
fn opens_in_a_folder_with_spaces_and_umlauts() {
    let (dir, _) = place();
    let path = dir.path().join("Jörg Müller Straße").join("mail.db");
    write_marker(&Store::open(&path, &key(1)).unwrap());
    assert!(path.exists());
}

#[test]
fn a_folder_in_place_of_the_file_is_an_error() {
    let (dir, _) = place();
    assert!(Store::open(dir.path(), &key(1)).is_err());
}

#[test]
fn fts5_finds_a_word() {
    let (_dir, path) = place();
    let store = Store::open(&path, &key(1)).unwrap();
    store
        .db
        .execute_batch(
            "CREATE VIRTUAL TABLE words USING fts5(body);
             INSERT INTO words VALUES ('Train tickets for Monday'), ('Invoice 2041');",
        )
        .unwrap();
    let found: String = store
        .db
        .query_row(
            "SELECT body FROM words WHERE words MATCH 'tickets'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(found, "Train tickets for Monday");
}

#[test]
fn second_writer_waits() {
    let (_dir, path) = place();
    let first = Store::open(&path, &key(1)).unwrap();
    write_marker(&first);
    let second = Store::open(&path, &key(1)).unwrap();
    first.db.execute_batch("BEGIN IMMEDIATE").unwrap();
    let waiting = thread::spawn(move || {
        let start = Instant::now();
        second.db.execute("INSERT INTO notes VALUES ('two')", [])?;
        Ok::<_, rusqlite::Error>(start.elapsed())
    });
    thread::sleep(Duration::from_millis(300));
    first
        .db
        .execute("INSERT INTO notes VALUES ('one')", [])
        .unwrap();
    first.db.execute_batch("COMMIT").unwrap();
    assert!(waiting.join().unwrap().unwrap() >= Duration::from_millis(200));
    let count: i64 = first
        .db
        .query_row("SELECT count(*) FROM notes", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 3);
}

#[test]
fn foreign_keys_are_checked_and_temp_data_stays_in_memory() {
    let (_dir, path) = place();
    let store = Store::open(&path, &key(1)).unwrap();
    let pragma = |name: &str| -> i64 {
        store
            .db
            .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .unwrap()
    };
    assert_eq!(pragma("foreign_keys"), 1);
    assert_eq!(pragma("temp_store"), 2);
}

#[test]
fn two_first_starts_at_once_both_open_the_new_database() {
    for _ in 0..20 {
        let (_dir, path) = place();
        let start = Barrier::new(2);
        thread::scope(|scope| {
            let opens = [(); 2].map(|()| {
                scope.spawn(|| {
                    start.wait();
                    Store::open(&path, &key(1)).map(drop)
                })
            });
            for open in opens {
                open.join().unwrap().unwrap();
            }
        });
    }
}

/// Answers slowly, so that two starts overlap between reading and writing.
#[derive(Default)]
struct SlowSecrets(MemorySecrets);

impl SecretStore for SlowSecrets {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, SecretError> {
        let found = self.0.get(name);
        thread::sleep(Duration::from_millis(100));
        found
    }
    fn set(&self, name: &str, value: &[u8]) -> Result<(), SecretError> {
        self.0.set(name, value)
    }
    fn delete(&self, name: &str) -> Result<(), SecretError> {
        self.0.delete(name)
    }
}

#[test]
fn two_first_starts_at_once_agree_on_one_key() {
    let (_dir, path) = place();
    let secrets = SlowSecrets::default();
    thread::scope(|scope| {
        let opens =
            [(); 2].map(|()| scope.spawn(|| Store::open_with_keyring(&path, &secrets).map(drop)));
        for open in opens {
            open.join().unwrap().unwrap();
        }
    });
    Store::open_with_keyring(&path, &secrets).unwrap();
}

#[test]
fn a_database_whose_key_is_gone_is_reported_and_kept() {
    let (_dir, path) = place();
    write_marker(&Store::open(&path, &key(1)).unwrap());
    let before = fs::read(&path).unwrap();
    assert!(matches!(
        Store::open_with_keyring(&path, &MemorySecrets::default()),
        Err(StoreError::Secret(SecretError::KeyMissing))
    ));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn an_open_that_never_ends_elsewhere_is_reported() {
    let (_dir, path) = place();
    let _held = OpenLock::take(&path, Duration::ZERO).unwrap();
    assert!(matches!(
        OpenLock::take(&path, Duration::from_millis(50)),
        Err(StoreError::Busy)
    ));
}

#[test]
fn a_damaged_or_cut_database_is_not_readable_and_kept() {
    let (_dir, path) = place();
    write_marker(&Store::open(&path, &key(1)).unwrap());
    let whole = fs::read(&path).unwrap();
    let mut flipped = whole.clone();
    flipped[100] ^= 1;
    for damaged in [flipped, whole[..1000].to_vec()] {
        fs::write(&path, &damaged).unwrap();
        assert!(matches!(
            Store::open(&path, &key(1)),
            Err(StoreError::NotReadable)
        ));
        assert_eq!(fs::read(&path).unwrap(), damaged);
    }
}

/// SQLite does not wait if a step that has read already wants to write.
#[test]
fn a_step_that_reads_first_waits_too() {
    let (_dir, path) = place();
    let mut first = Store::open(&path, &key(1)).unwrap();
    let mut second = Store::open(&path, &key(1)).unwrap();
    let account = accounts::add(&mut first, "me@example.com");
    let inbox = accounts::remote("INBOX", Some(barre_net::Role::Inbox));
    first.set_folders(account, &[inbox]).unwrap();
    let folder = first.places(account).unwrap()[0].id;
    let started = std::sync::Barrier::new(2);
    thread::scope(|scope| {
        scope.spawn(|| {
            let step = first.db.transaction().unwrap();
            step.execute("INSERT INTO setting VALUES ('slow', '1')", [])
                .unwrap();
            started.wait();
            thread::sleep(Duration::from_millis(300));
            step.commit().unwrap();
        });
        started.wait();
        second
            .upsert_headers(folder, &[messages::new(1, "one")])
            .unwrap();
    });
}

#[test]
fn a_full_disk_leaves_nothing_half_written() {
    let (_dir, mut store, _, [inbox, ..]) = messages::mailbox();
    let pages: i64 = store
        .db
        .query_row("PRAGMA page_count", [], |row| row.get(0))
        .unwrap();
    let limit = |store: &Store, pages: i64| {
        let limit = format!("PRAGMA max_page_count = {pages}");
        store.db.query_row(&limit, [], |_| Ok(())).unwrap();
    };
    limit(&store, pages + 3);
    let many: Vec<_> = (1..=2_000).map(|n| messages::new(n, "News")).collect();
    let error = store.upsert_headers(inbox, &many).unwrap_err();
    assert!(matches!(error, StoreError::Full), "{error}");
    assert!(error.to_string().contains("disk is full"));
    let rows = |store: &Store| store.rows(&View::AllInboxes, 5_000, 0).unwrap().len();
    assert_eq!(rows(&store), 0);
    assert!(store.is_whole());
    // The user made room.
    limit(&store, pages + 100_000);
    store.upsert_headers(inbox, &many).unwrap();
    assert_eq!(rows(&store), 2_000);
}

#[test]
fn a_full_disk_is_named_for_files_too() {
    let error = StoreError::from(std::io::Error::from(std::io::ErrorKind::StorageFull));
    assert!(matches!(error, StoreError::Full), "{error}");
}
