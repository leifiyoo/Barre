use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::StoreError;

const PAUSE: Duration = Duration::from_millis(20);

/// Lets one opener at a time through, across threads and processes.
///
/// SQLite does not wait when two connections switch a new file to its
/// write-ahead log, and two first starts would each store their own key. The
/// system releases the lock if the process dies.
pub(super) struct OpenLock(#[expect(dead_code, reason = "dropping it unlocks")] File);

impl OpenLock {
    /// Waits up to `patience` for the lock of the database at `path`.
    pub(super) fn take(path: &Path, patience: Duration) -> Result<Self, StoreError> {
        let mut name = path.as_os_str().to_owned();
        name.push(".lock");
        let file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(Path::new(&name))?;
        let start = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self(file)),
                Err(TryLockError::WouldBlock) if start.elapsed() < patience => {
                    thread::sleep(PAUSE);
                }
                Err(TryLockError::WouldBlock) => return Err(StoreError::Busy),
                Err(TryLockError::Error(error)) => return Err(error.into()),
            }
        }
    }
}
