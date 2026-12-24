//! Files that leave the encrypted store because the user saves or opens them.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::log;

const FOLDER: &str = "open";

/// Writes a file that Windows treats like a download: it warns before a program
/// starts, and Office opens documents without their macros.
///
/// The file has its name only when it is whole and marked.
pub(super) fn save(to: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut half = to.as_os_str().to_owned();
    half.push(".part");
    let half = PathBuf::from(half);
    let written = write_marked(&half, bytes).and_then(|()| fs::rename(&half, to));
    if written.is_err() {
        // It may never have been there.
        let _ = fs::remove_file(&half);
    }
    written
}

fn write_marked(path: &Path, bytes: &[u8]) -> io::Result<()> {
    // Not over a file of the user that happens to have this name.
    let mut file = File::create_new(path)?;
    let mut mark = path.as_os_str().to_owned();
    mark.push(":Zone.Identifier");
    // A USB stick with FAT has no place for the mark. The file is still wanted.
    if fs::write(mark, "[ZoneTransfer]\r\nZoneId=3\r\n").is_err() {
        log::note("a file was saved without the mark of a download");
    }
    file.write_all(bytes)?;
    file.sync_all()
}

/// Why a file is not there, for the user.
pub(super) fn reason(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::PermissionDenied => "Windows does not allow it, or the file is in use.",
        io::ErrorKind::StorageFull => "The disk is full.",
        io::ErrorKind::NotFound => "This folder does not exist.",
        io::ErrorKind::AlreadyExists => "A half saved file is in the way.",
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
        let mut number = [0; 8];
        getrandom::fill(&mut number).map_err(io::Error::other)?;
        let folder = format!("{:016x}", u64::from_ne_bytes(number));
        let folder = self.folder.join(folder);
        fs::create_dir_all(&folder)?;
        let path = folder.join(name);
        save(&path, bytes)?;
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
