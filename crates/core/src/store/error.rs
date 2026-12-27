use std::io;

use rusqlite::ErrorCode;
use thiserror::Error;

use crate::secrets::SecretError;

/// Why the mail database could not be used. Each message can be shown as it is.
#[derive(Debug, Error)]
pub enum StoreError {
    /// Wrong key, a damaged file or a file of another program.
    #[error(
        "The mail database cannot be read. It is damaged or belongs to another key. \
         Delete all data, and Barre gets your mail from the server again."
    )]
    NotReadable,
    #[error("The mail database is from a newer version of Barre. Install that version again.")]
    Newer,
    #[error("Another Barre window is still opening the mail database. Try again.")]
    Busy,
    #[error(transparent)]
    Secret(#[from] SecretError),
    #[error("The mail database cannot be opened: {0}")]
    Io(#[source] io::Error),
    #[error("The disk is full. Barre needs more room to store mail.")]
    Full,
    #[error("A stored message is damaged.")]
    FileDamaged,
    #[error("The mail database reported an error: {0}")]
    Database(#[source] rusqlite::Error),
    #[error("The system did not provide random numbers for a new key.")]
    Random,
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::NotReadable,
            Some(ErrorCode::DiskFull) => Self::Full,
            _ => Self::Database(error),
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull => Self::Full,
            _ => Self::Io(error),
        }
    }
}
