//! Files that leave the encrypted store because the user saves or opens them.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::log;

const FOLDER: &str = "open";

/// Whether Windows knows that a file is from the internet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Set,
    /// A USB stick with FAT has no place for it.
    Missing,
}

/// Writes a file that Windows treats like a download: it warns before a program
/// starts, and Office opens documents without their macros.
///
/// The file has its name only when it is whole.
pub(super) fn save(to: &Path, bytes: &[u8]) -> io::Result<Mark> {
    let mut half = to.as_os_str().to_owned();
    half.push(format!(".{:08x}.part", random()? as u32));
    let half = PathBuf::from(half);
    // Fails if there is one with this name. Only what is ours is removed below.
    let file = File::create_new(&half)?;
    let written = fill(file, &half, bytes).and_then(|mark| {
        fs::rename(&half, to)?;
        Ok(mark)
    });
    if written.is_err() {
        // The reason is reported, and this would be another.
        let _ = fs::remove_file(&half);
    }
    written
}

fn fill(mut file: File, path: &Path, bytes: &[u8]) -> io::Result<Mark> {
    let mut stream = path.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    let mark = match fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n") {
        Ok(()) => Mark::Set,
        Err(_) => Mark::Missing,
    };
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(mark)
}

fn random() -> io::Result<u64> {
    let mut number = [0; 8];
    getrandom::fill(&mut number).map_err(io::Error::other)?;
    Ok(u64::from_ne_bytes(number))
}

/// Why a file is not there, for the user.
pub(super) fn reason(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::PermissionDenied => "Windows does not allow it, or the file is in use.",
        io::ErrorKind::StorageFull => "The disk is full.",
        io::ErrorKind::NotFound => "This folder does not exist.",
        io::ErrorKind::Unsupported => "Windows could not mark it as a download.",
        _ => "The disk did not take it.",
    }
}

/// Copies of attachments that other programs have open. They are not encrypted,
/// so they go when Barre locks, ends or starts.
pub(super) struct TakenOut {
    folder: PathBuf,
    /// Once closed, nothing is added. A slow attachment could come after the
    /// folder was emptied.
    closed: Mutex<bool>,
}

impl TakenOut {
    pub fn new(data: &Path) -> Self {
        Self {
            folder: data.join(FOLDER),
            closed: Mutex::new(false),
        }
    }

    /// `None` if Barre is closing the mail.
    pub fn add(&self, name: &str, bytes: &[u8]) -> io::Result<Option<PathBuf>> {
        let closed = self.closed();
        if *closed {
            return Ok(None);
        }
        // A folder for each, because two files can have the same name.
        let folder = self.folder.join(format!("{:016x}", random()?));
        fs::create_dir_all(&folder)?;
        let path = folder.join(name);
        if save(&path, bytes)? == Mark::Missing {
            // The other program would trust it like a file of the user.
            remove(&path);
            return Err(io::ErrorKind::Unsupported.into());
        }
        // Changes would be lost, so the other program should ask for a place.
        let mut rights = fs::metadata(&path)?.permissions();
        rights.set_readonly(true);
        fs::set_permissions(&path, rights)?;
        Ok(Some(path))
    }

    pub fn close(&self) {
        *self.closed() = true;
        empty(&self.folder);
    }

    fn closed(&self) -> MutexGuard<'_, bool> {
        self.closed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What was left when Barre ended without closing.
pub(super) fn clear(data: &Path) {
    empty(&data.join(FOLDER));
}

/// Leaves what another program still holds. The next start tries again.
fn empty(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for one in entries.flatten() {
        // A link would lead out of the folder.
        if one.file_type().is_ok_and(|kind| kind.is_dir()) {
            for file in fs::read_dir(one.path()).into_iter().flatten().flatten() {
                remove(&file.path());
            }
        }
        if fs::remove_dir(one.path()).is_err() {
            log::note("an opened attachment is still in use");
        }
    }
}

fn remove(file: &Path) {
    if let Ok(found) = fs::symlink_metadata(file) {
        let mut rights = found.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        rights.set_readonly(false);
        // Without the right to do so, removing fails as well.
        let _ = fs::set_permissions(file, rights);
    }
    // The folder then stays, which is noted.
    let _ = fs::remove_file(file);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_save_leaves_the_files_of_the_user_alone() {
        let folder = tempfile::tempdir().unwrap();
        let mine = folder.path().join("a.txt.part");
        fs::write(&mine, "mine").unwrap();
        assert_eq!(save(&folder.path().join("a.txt"), b"x").unwrap(), Mark::Set);
        // Nothing can take the place of a folder.
        let taken = folder.path().join("b.txt");
        fs::create_dir_all(taken.join("inside")).unwrap();
        save(&taken, b"x").unwrap_err();
        assert_eq!(fs::read_to_string(&mine).unwrap(), "mine");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 3);
    }
}
