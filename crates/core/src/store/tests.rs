use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{fs, thread};

use tempfile::TempDir;

use super::*;

const MARKER: &str = "the-meeting-is-in-room-17";

fn place() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mail.db");
    (dir, path)
}

fn key(byte: u8) -> DbKey {
    DbKey::from_bytes([byte; 32])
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
    assert!(checked >= 2, "expected the database and its log");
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
