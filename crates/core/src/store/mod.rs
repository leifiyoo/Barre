//! The encrypted mail database.

mod accounts;
mod actions;
mod bodies;
mod cut_off;
mod error;
mod files;
mod folders;
mod gone;
mod key;
mod line;
mod lock;
mod look;
mod messages;
mod migrate;
mod outgoing;
mod people;
mod rescue;
mod rows;
mod schema;
mod search;
mod settings;
#[cfg(test)]
mod tests;
mod threads;
mod unsure;
mod waiting;
mod written;

pub use accounts::{NewStoredAccount, StoredLogin};
pub use actions::{Moved, Moves, Target};
pub use bodies::{BodyState, Location, MessageFacts};
pub(crate) use cut_off::LATER;
pub use error::StoreError;
pub use files::MailFiles;
pub use folders::{FolderPlace, SyncState};
pub use key::DbKey;
pub use messages::{MessageKey, NewMessage};
pub use outgoing::{Copy, Delay, Envelope};
pub use waiting::{Affected, Change, Waiting};
pub use written::People;

use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

use crate::secrets::{SecretStore, load_or_create_db_key};
use lock::OpenLock;

/// How long a write or an open waits for another one before it fails.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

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
        db.set_prepared_statement_cache_capacity(64);
        // A step that reads before it writes would fail at once while the other
        // connection writes, whatever the timeout is.
        db.set_transaction_behavior(TransactionBehavior::Immediate);
        migrate::migrate(&mut db, schema::VERSIONS)?;
        Ok(Self { db })
    }
}

fn create_folder(path: &Path) -> Result<(), StoreError> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    Ok(())
}
