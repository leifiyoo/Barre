//! Files and directories owned by Barre, not the targets of links.

use std::{fs, io, path::Path};

/// Windows junctions are reparse points; not all of them look like symlinks.
pub(crate) fn plain_entry(entry: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if entry.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !entry.is_symlink()
}

/// The metadata must describe the directory entry, without following a link.
pub(crate) fn plain_directory(path: &Path) -> io::Result<bool> {
    let entry = fs::symlink_metadata(path)?;
    Ok(entry.is_dir() && plain_entry(&entry))
}

/// Ordinary files only. In particular, do not open a named pipe just to check
/// its metadata: opening it can wait forever for a writer.
pub(crate) fn open_regular(path: &Path) -> io::Result<(fs::File, fs::Metadata)> {
    if !fs::metadata(path)?.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let file = fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok((file, meta))
}

#[cfg(all(unix, test))]
mod tests {
    use super::*;

    #[test]
    fn opening_mail_does_not_wait_for_a_named_pipe_writer() {
        use std::{process::Command, sync::mpsc, thread, time::Duration};

        let dir = tempfile::tempdir().unwrap();
        let pipe = dir.path().join("synthetic.eml");
        assert!(
            Command::new("mkfifo")
                .arg(&pipe)
                .status()
                .unwrap()
                .success()
        );
        let path = pipe.clone();
        let (sent, received) = mpsc::channel();
        let reader = thread::spawn(move || {
            let _ = sent.send(open_regular(&path).is_err());
        });
        // With the old open-before-check order, opening the FIFO waited
        // indefinitely. Never hang the suite while detecting that regression.
        let result = received.recv_timeout(Duration::from_secs(3));
        if result.is_err() {
            thread::spawn(move || {
                let _ = fs::OpenOptions::new().write(true).open(pipe);
            });
        }
        assert_eq!(result, Ok(true));
        reader.join().unwrap();
    }

    #[test]
    fn special_files_are_not_mail() {
        assert!(open_regular(Path::new("/dev/null")).is_err());
    }
}
