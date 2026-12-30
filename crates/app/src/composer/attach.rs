use barre_i18n::{key, t, tf};
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use barre_core::mime::DraftFile;

/// Most servers refuse mail over 25 MB, and sending turns 3 bytes into 4.
pub const MOST_BYTES: u64 = 18 * 1024 * 1024;
pub const TOO_LARGE: &str = key("Attachments can have 18 MB together. Most servers refuse more.");

/// Reads files to attach. `used` is the size of those already there. Runs off
/// the UI thread.
pub fn read_files(paths: &[PathBuf], mut used: u64) -> Result<Vec<DraftFile>, String> {
    let mut files = Vec::new();
    for path in paths {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        let about = std::fs::metadata(path).map_err(|_| unreadable(&name))?;
        if about.is_dir() {
            return Err(tf(
                "\"{name}\" is a folder. Attach the files in it.",
                &[("name", &name)],
            ));
        }
        if !about.is_file() {
            return Err(unreadable(&name));
        }
        let remaining = MOST_BYTES.saturating_sub(used);
        if used > MOST_BYTES || about.len() > remaining {
            return Err(t(TOO_LARGE).into());
        }
        let file = File::open(path).map_err(|_| unreadable(&name))?;
        let bytes = read_bounded(file, remaining, &name)?;
        used += bytes.len() as u64;
        files.push(DraftFile {
            mime: mime_of(path).into(),
            name,
            bytes,
        });
    }
    Ok(files)
}

/// The source can grow, or its filesystem can report zero before a read.
fn read_bounded(source: impl Read, remaining: u64, name: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    source
        .take(remaining + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| unreadable(name))?;
    if bytes.len() as u64 > remaining {
        return Err(t(TOO_LARGE).into());
    }
    Ok(bytes)
}

fn unreadable(name: &str) -> String {
    tf("\"{name}\" could not be read.", &[("name", name)])
}

/// The type by the ending. The receiver decides for itself anyway.
fn mime_of(path: &Path) -> &'static str {
    let ending = path
        .extension()
        .map(|ending| ending.to_string_lossy().to_lowercase());
    match ending.as_deref() {
        Some("pdf") => "application/pdf",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("txt" | "log" | "md") => "text/plain",
        Some("csv") => "text/csv",
        Some("zip") => "application/zip",
        Some("mp4") => "video/mp4",
        Some("mp3") => "audio/mpeg",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actual_bytes_must_fit_even_if_the_file_size_changed() {
        let mut source = &b"abcdef"[..];
        assert!(read_bounded(&mut source, 2, "notes.txt").is_err());
        assert_eq!(source, b"def");
        assert_eq!(read_bounded(source, 3, "notes.txt").unwrap(), b"def");
        assert!(read_bounded(&b""[..], 0, "empty.txt").unwrap().is_empty());
    }

    #[test]
    fn files_are_read_with_name_and_type() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Übersicht.PDF");
        std::fs::write(&path, b"abc").unwrap();
        let files = read_files(&[path], 0).unwrap();
        assert_eq!(files[0].name, "Übersicht.PDF");
        assert_eq!(files[0].mime, "application/pdf");
        assert_eq!(files[0].bytes, b"abc");
    }

    #[test]
    fn what_cannot_be_attached_is_named() {
        let folder = tempfile::tempdir().unwrap();
        let error = read_files(&[folder.path().join("gone.txt")], 0).unwrap_err();
        assert_eq!(error, "\"gone.txt\" could not be read.");
        let error = read_files(&[folder.path().into()], 0).unwrap_err();
        assert!(error.contains("is a folder"));
    }

    #[test]
    fn the_limit_counts_all_files_together() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("a.txt");
        std::fs::write(&path, b"abc").unwrap();
        assert!(read_files(std::slice::from_ref(&path), MOST_BYTES - 3).is_ok());
        let error = read_files(&[path], MOST_BYTES - 2).unwrap_err();
        assert!(error.contains("18 MB"));
    }
}
