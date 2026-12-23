//! The encrypted mail database.

mod error;
mod key;
#[cfg(test)]
mod tests;

pub use error::StoreError;
pub use key::DbKey;

use std::fs;
use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

/// How long a write waits for another connection before it fails.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// The open database. Dropping it closes the file.
pub struct Store {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the schema comes in milestone 4")
    )]
    db: Connection,
}

impl Store {
    /// Opens the database at `path`, or creates it if there is no file yet.
    ///
    /// A file that `key` does not open is reported and left as it is.
    pub fn open(path: &Path, key: &DbKey) -> Result<Self, StoreError> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let db = Connection::open(path)?;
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
        Ok(Self { db })
    }
}
