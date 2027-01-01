//! The encrypted mail database.

mod accounts;
mod actions;
mod ai;
mod attachments;
mod bodies;
mod cut_off;
mod error;
mod faces;
mod files;
mod filters;
mod folders;
mod followup;
mod gone;
mod important;
mod key;
mod line;
mod lists;
mod lock;
mod look;
mod messages;
mod migrate;
mod muted;
mod outgoing;
mod people;
mod planned;
mod previews;
mod rescue;
mod rows;
mod schema;
mod search;
mod settings;
mod snooze;
mod summaries;
#[cfg(test)]
pub(crate) mod tests;
mod threads;
mod unsure;
mod waiting;
mod written;

pub use accounts::{NewStoredAccount, StoredLogin};
pub use actions::{Moved, Moves, Target};
pub use bodies::{BodyState, Location, MessageFacts};
pub(crate) use cut_off::LATER;
pub use error::StoreError;
pub use faces::Face;
pub use files::MailFiles;
pub use filters::Arrived;
pub use folders::{FolderPlace, SyncState};
pub use key::DbKey;
pub use messages::{MessageKey, NewMessage};
pub(crate) use outgoing::SendOptions;
pub use outgoing::{Copy, Delay, Envelope};
pub use waiting::{Affected, Change, Waiting};
pub use written::People;

use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io, thread};

use rusqlite::{Connection, TransactionBehavior};

use crate::lock::load_or_create_db_key;
use crate::secrets::SecretStore;
use lock::OpenLock;

/// How long a write or an open waits for another one before it fails.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
/// Enough for the tables that the lists go through.
const CACHE_KIB: i64 = 32 * 1024;

/// The open database. Dropping it closes the file.
///
/// All calls block, so they never run on the UI thread.
pub struct Store {
    db: Connection,
}

impl Store {
    /// Opens the database at `path`, or creates it if there is no file yet.
    ///
    /// A file that `key` does not open is reported and left as it is. Only the
    /// first page is checked here: damage further in shows up as `NotReadable`
    /// when a query reaches it.
    pub fn open(path: &Path, key: &DbKey) -> Result<Self, StoreError> {
        create_folder(path)?;
        let _lock = OpenLock::take(path, BUSY_TIMEOUT)?;
        Self::open_locked(path, key)
    }

    /// Opens the database with the key from the keyring. The first start
    /// creates both. The key also opens a second connection and the files.
    ///
    /// Looking for the file, creating the key and creating the database happen
    /// under one lock. Otherwise two first starts could each store a key, and
    /// the database would be left with the one that was overwritten.
    pub fn open_with_keyring(
        path: &Path,
        secrets: &dyn SecretStore,
    ) -> Result<(Self, DbKey), StoreError> {
        create_folder(path)?;
        let _lock = OpenLock::take(path, BUSY_TIMEOUT)?;
        let key = load_or_create_db_key(secrets, path.try_exists()?)?;
        Ok((Self::open_locked(path, &key)?, key))
    }

    /// Deletes the database with all files that SQLite keeps beside it.
    pub fn delete(path: &Path) -> Result<(), StoreError> {
        for ending in ["", "-wal", "-shm", "-journal", ".lock"] {
            let mut name = path.as_os_str().to_owned();
            name.push(ending);
            delete(|| fs::remove_file(Path::new(&name)))?;
        }
        Ok(())
    }

    fn open_locked(path: &Path, key: &DbKey) -> Result<Self, StoreError> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(BUSY_TIMEOUT)?;
        // SQLCipher prints to stderr on a wrong key unless this comes first.
        db.execute_batch("PRAGMA cipher_log_level = NONE")?;
        db.execute_batch(&key.pragma())?;
        // Nothing above touches the file. This read proves that the key fits,
        // before the next statements may write.
        db.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(()))?;
        // Sorting on disk would leave mail in an unencrypted temporary file.
        db.execute_batch(
            "PRAGMA temp_store = MEMORY;
             PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;",
        )?;
        // Every page from disk has to be decrypted. With the 2 MB that SQLite
        // keeps, a list of senders read the same pages over and over, and
        // everything else waited for it. A negative number is in KiB.
        db.pragma_update(None, "cache_size", -CACHE_KIB)?;
        db.set_prepared_statement_cache_capacity(64);
        // A step that reads before it writes would fail at once while the other
        // connection writes, whatever the timeout is.
        db.set_transaction_behavior(TransactionBehavior::Immediate);
        migrate::migrate(&mut db, schema::VERSIONS)?;
        Ok(Self { db })
    }
}

/// Tries for a while. A virus scanner can hold a file for a moment, and a
/// connection that just ended as well.
fn delete(work: impl Fn() -> io::Result<()>) -> Result<(), StoreError> {
    let start = Instant::now();
    loop {
        match work() {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) if start.elapsed() > BUSY_TIMEOUT => return Err(error.into()),
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
}

fn create_folder(path: &Path) -> Result<(), StoreError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(())
}
