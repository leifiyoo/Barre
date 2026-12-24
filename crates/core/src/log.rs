//! A small log file for looking into problems.
//!
//! It never holds mail, addresses, folder names, passwords or the words of a
//! server, because any of them could tell something about the user. So `note`
//! gets only sentences from this program, and `describe` leaves out the rest.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use barre_net::NetError;
use jiff::Timestamp;

use crate::store::StoreError;
use crate::sync::SyncError;

/// Then a new file starts. The one before is kept, older ones are not.
const LARGEST: u64 = 512 * 1024;

static LOG: Mutex<Option<Log>> = Mutex::new(None);

/// Writes to `barre.log` in this folder from now on.
pub fn start(folder: &Path) -> io::Result<()> {
    let log = Log::open(folder)?;
    *LOG.lock().unwrap_or_else(PoisonError::into_inner) = Some(log);
    Ok(())
}

/// Does nothing before `start`, as in tests and in the demo.
pub fn note(sentence: &str) {
    #[cfg(test)]
    tests::check(sentence);
    let mut log = LOG.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(log) = log.as_mut() {
        // A log that cannot be written is no reason to stop.
        let _ = log.write(sentence);
    }
}

/// Deletes what was written so far, and goes on in a new file.
pub fn clear() {
    let mut log = LOG.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = log.take() {
        // Without a log, everything else still works.
        *log = old.clear().ok();
    }
}

/// An error without anything that a server or a file name added to it.
pub fn describe(error: &SyncError) -> String {
    match error {
        SyncError::Net(NetError::Refused(_)) => "The mail server refused.".into(),
        SyncError::Net(NetError::MailboxFull(_)) => "The mailbox is full.".into(),
        // Our own words and the shape of the answer, never what is in it.
        SyncError::Net(NetError::Odd(shape)) => format!("{error} ({shape})"),
        SyncError::Store(StoreError::Database(error)) => match error.sqlite_error_code() {
            Some(code) => format!("The mail database reported {code:?}."),
            None => "The mail database reported an error.".into(),
        },
        SyncError::Store(StoreError::Io(error)) => {
            format!("A file could not be used: {:?}.", error.kind())
        }
        SyncError::Net(_)
        | SyncError::Store(_)
        | SyncError::Worker
        | SyncError::Unreadable
        | SyncError::Stopped => error.to_string(),
    }
}

struct Log {
    path: PathBuf,
    file: File,
    size: u64,
}

impl Log {
    fn open(folder: &Path) -> io::Result<Self> {
        fs::create_dir_all(folder)?;
        let path = folder.join("barre.log");
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        Ok(Self { path, file, size })
    }

    fn clear(self) -> io::Result<Self> {
        let Self { path, file, .. } = self;
        drop(file);
        for old in [&path, &path.with_extension("old.log")] {
            match fs::remove_file(old) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Self::open(path.parent().unwrap_or(&path))
    }

    fn write(&mut self, sentence: &str) -> io::Result<()> {
        if self.size >= LARGEST {
            // Windows cannot replace a file that this process has open, so the
            // new one is opened under its name only after the move.
            fs::rename(&self.path, self.path.with_extension("old.log"))?;
            self.file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
            self.size = 0;
        }
        let line = format!("{} {sentence}\n", Timestamp::now().strftime("%F %T"));
        self.file.write_all(line.as_bytes())?;
        self.size += line.len() as u64;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the invented accounts and mails of the tests are made of.
    const PRIVATE: [&str; 12] = [
        "@",
        "example",
        "invented",
        "Pa55word",
        "passphrase",
        "access-",
        "refresh-",
        "mail 1",
        "mail 2",
        "Text of",
        "hostile",
        "INBOX",
    ];

    fn is_private(sentence: &str) -> bool {
        PRIVATE.iter().any(|part| sentence.contains(part))
    }

    /// Ends the test program. A panic could stay inside a task of the engine.
    pub fn check(sentence: &str) {
        if is_private(sentence) {
            eprintln!("The log would show something private: {sentence}");
            std::process::exit(101);
        }
    }

    #[test]
    fn private_lines_are_noticed() {
        assert!(is_private("account 1: mia@example.com is over quota"));
        assert!(!is_private("account 1: The mail server cannot be reached."));
    }

    #[test]
    fn a_full_log_starts_again_and_keeps_the_one_before() {
        let folder = tempfile::tempdir().unwrap();
        let mut log = Log::open(folder.path()).unwrap();
        let line = "a".repeat(1_000);
        for _ in 0..1_200 {
            log.write(&line).unwrap();
        }
        log.write("the last one").unwrap();
        let sizes: Vec<_> = fs::read_dir(folder.path())
            .unwrap()
            .map(|file| file.unwrap().metadata().unwrap().len())
            .collect();
        assert_eq!(sizes.len(), 2);
        assert!(sizes.iter().all(|size| *size < LARGEST + 2_000));
        let now = fs::read_to_string(folder.path().join("barre.log")).unwrap();
        assert!(now.ends_with(" the last one\n"));
    }

    #[test]
    fn clearing_takes_the_one_before_as_well() {
        let folder = tempfile::tempdir().unwrap();
        let mut log = Log::open(folder.path()).unwrap();
        log.write("something").unwrap();
        fs::write(folder.path().join("barre.old.log"), "older").unwrap();
        let mut log = log.clear().unwrap();
        log.write("new").unwrap();
        let files: Vec<_> = fs::read_dir(folder.path()).unwrap().collect();
        assert_eq!(files.len(), 1);
        let now = fs::read_to_string(folder.path().join("barre.log")).unwrap();
        assert!(now.ends_with(" new\n") && now.lines().count() == 1);
    }

    #[test]
    fn the_words_of_a_server_stay_out() {
        let secret = || "mia@example.com is over quota".to_owned();
        for error in [NetError::Refused(secret()), NetError::MailboxFull(secret())] {
            let text = describe(&error.into());
            assert!(!text.contains("mia") && !text.is_empty(), "{text}");
        }
        let error = rusqlite::Error::InvalidColumnName(secret());
        let text = describe(&SyncError::Store(StoreError::Database(error)));
        assert!(!text.contains("mia"), "{text}");
        let error = io::Error::other(secret());
        let text = describe(&SyncError::Store(StoreError::Io(error)));
        assert!(!text.contains("mia"), "{text}");
    }
}
