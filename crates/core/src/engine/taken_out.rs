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
    let mut options = File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(&half)?;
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

/// Saves into `folder` without touching a file that is there: the new one gets a
/// number, as with downloads.
pub(super) fn save_new(folder: &Path, name: &str, bytes: &[u8]) -> io::Result<Mark> {
    let (stem, ending) = match name.rsplit_once('.') {
        Some((stem, ending)) if !stem.is_empty() => (stem, format!(".{ending}")),
        _ => (name, String::new()),
    };
    for number in 1..1000 {
        let to = match number {
            1 => folder.join(name),
            number => folder.join(format!("{stem} ({number}){ending}")),
        };
        // Also a folder or a dead link has the name.
        if fs::symlink_metadata(&to).is_ok() {
            continue;
        }
        // Takes the name, so that nothing else gets it while the file is written.
        match File::create_new(&to) {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
        let saved = save(&to, bytes);
        if saved.is_err() {
            // It is the empty file from above.
            let _ = fs::remove_file(&to);
        }
        return saved;
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

fn fill(mut file: File, path: &Path, bytes: &[u8]) -> io::Result<Mark> {
    let mark = mark(path);
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(mark)
}

#[cfg(windows)]
fn mark(path: &Path) -> Mark {
    let mut stream = path.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    match fs::write(stream, "[ZoneTransfer]\r\nZoneId=3\r\n") {
        Ok(()) => Mark::Set,
        Err(_) => Mark::Missing,
    }
}

/// Gatekeeper then asks before a program from this file starts.
#[cfg(target_os = "macos")]
fn mark(path: &Path) -> Mark {
    let value = b"0081;00000000;Barre;";
    match xattr::set(path, "com.apple.quarantine", value) {
        Ok(()) => Mark::Set,
        Err(_) => Mark::Missing,
    }
}

/// Linux has no such mark. The file is written without the right to run, so
/// nothing starts from it by itself.
#[cfg(target_os = "linux")]
fn mark(_path: &Path) -> Mark {
    Mark::Set
}

fn random() -> io::Result<u64> {
    let mut number = [0; 8];
    getrandom::fill(&mut number).map_err(io::Error::other)?;
    Ok(u64::from_ne_bytes(number))
}

/// Why a file is not there, for the user.
pub(super) fn reason(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::PermissionDenied => "The system does not allow it, or the file is in use.",
        io::ErrorKind::StorageFull => "The disk is full.",
        io::ErrorKind::NotFound => "This folder does not exist.",
        io::ErrorKind::Unsupported => "The system could not mark it as a download.",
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
        let mut directories = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            directories.mode(0o700);
        }
        directories.recursive(true).create(&self.folder)?;
        if !crate::local_files::plain_directory(&self.folder)? {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let folder = self.folder.join(format!("{:016x}", random()?));
        directories.recursive(false).create(&folder)?;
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
    if !crate::local_files::plain_directory(folder).unwrap_or(false) {
        return;
    }
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for one in entries.flatten() {
        // A link would lead out of the folder.
        if crate::local_files::plain_directory(&one.path()).unwrap_or(false) {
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
    // Unix unlinks a read-only file without changing its mode. In
    // particular, never change the permissions of another file through a link.
    #[cfg(windows)]
    if let Ok(found) = fs::symlink_metadata(file)
        && found.is_file()
    {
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

    #[cfg(unix)]
    #[test]
    fn an_open_attachment_is_private_before_and_after_use() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let taken = TakenOut::new(dir.path());
        let path = taken.add("letter.txt", b"fixture").unwrap().unwrap();
        for entry in [&path, &path.parent().unwrap().to_path_buf()] {
            assert_eq!(fs::metadata(entry).unwrap().permissions().mode() & 0o077, 0);
        }
        taken.close();
        assert!(!path.exists());
    }

    #[test]
    fn a_file_that_is_there_stays() {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("a.txt"), "mine").unwrap();
        fs::create_dir(folder.path().join("a (2).txt")).unwrap();
        save_new(folder.path(), "a.txt", b"one").unwrap();
        save_new(folder.path(), "a.txt", b"two").unwrap();
        save_new(folder.path(), ".env", b"x").unwrap();
        save_new(folder.path(), ".env", b"y").unwrap();
        let read = |name: &str| fs::read_to_string(folder.path().join(name)).unwrap();
        assert_eq!(read("a.txt"), "mine");
        assert_eq!(read("a (3).txt"), "one");
        assert_eq!(read("a (4).txt"), "two");
        assert_eq!(read(".env (2)"), "y");
        save_new(&folder.path().join("missing"), "a.txt", b"x").unwrap_err();
    }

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
