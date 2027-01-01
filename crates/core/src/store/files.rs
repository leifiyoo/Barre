use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use super::{DbKey, StoreError};
use crate::protocol::MessageId;

/// First byte of a file, so a later format can be told apart.
const VERSION: u8 = 1;
const NONCE: usize = 24;
/// The version, nonce and authentication tag surround one whole message.
const MAX_FILE: u64 = (1 + NONCE + 16 + barre_mime::LARGEST_MAIL) as u64;
const ENDING: &str = "mail";
const HOUR: Duration = Duration::from_secs(60 * 60);

/// Whole messages with their attachments, one encrypted file for each. The
/// database would grow by all of them otherwise.
pub struct MailFiles {
    folder: PathBuf,
    cipher: XChaCha20Poly1305,
}

impl MailFiles {
    /// Derives its own key from that of the database, so the two never encrypt
    /// with the same one.
    pub fn new(folder: PathBuf, key: &DbKey) -> Result<Self, StoreError> {
        let mut own = Zeroizing::new([0; 32]);
        Hkdf::<Sha256>::new(None, key.as_bytes())
            .expand(b"barre mail files 1", own.as_mut_slice())
            .map_err(|_| StoreError::FileDamaged)?;
        let cipher = XChaCha20Poly1305::new_from_slice(own.as_slice())
            .map_err(|_| StoreError::FileDamaged)?;
        fs::create_dir_all(&folder)?;
        require_directory(&folder)?;
        Ok(Self { folder, cipher })
    }

    pub fn delete_all(folder: &Path) -> Result<(), StoreError> {
        super::delete(|| fs::remove_dir_all(folder))
    }

    pub fn write(&self, id: MessageId, raw: &[u8]) -> Result<(), StoreError> {
        if raw.len() > barre_mime::LARGEST_MAIL {
            return Err(StoreError::FileDamaged);
        }
        let path = self.path(id);
        require_directory(&self.folder)?;
        let folder = path.parent().ok_or(StoreError::FileDamaged)?;
        match fs::create_dir(folder) {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            result => result?,
        }
        require_directory(folder)?;
        let mut nonce = [0; NONCE];
        getrandom::fill(&mut nonce).map_err(|_| StoreError::Random)?;
        let payload = Payload {
            msg: raw,
            aad: &bound_to(id),
        };
        let sealed = self
            .cipher
            .encrypt(&XNonce::from(nonce), payload)
            .map_err(|_| StoreError::FileDamaged)?;
        // The views and the sync each have a connection. Concurrent writers
        // must never truncate the same temporary file.
        let mut half = tempfile::Builder::new()
            .prefix("barre-")
            .suffix(".new")
            .tempfile_in(folder)?;
        half.write_all(&[VERSION])?;
        half.write_all(&nonce)?;
        half.write_all(&sealed)?;
        half.as_file().sync_all()?;
        half.persist(path).map_err(|error| error.error)?;
        Ok(())
    }

    /// `None` if there is no file.
    pub fn read(&self, id: MessageId) -> Result<Option<Vec<u8>>, StoreError> {
        let open = || {
            let path = self.checked_path(id)?;
            let entry = fs::symlink_metadata(&path)?;
            if !entry.is_file() || !crate::local_files::plain_entry(&entry) {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            crate::local_files::open_regular(&path)
        };
        let (file, meta) = match open() {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            file => file?,
        };
        let length = meta.len();
        if length > MAX_FILE {
            return Err(StoreError::FileDamaged);
        }
        let mut bytes =
            Vec::with_capacity(usize::try_from(length).map_err(|_| StoreError::FileDamaged)?);
        file.take(MAX_FILE + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_FILE {
            return Err(StoreError::FileDamaged);
        }
        let Some((&[VERSION], rest)) = bytes.split_first_chunk() else {
            return Err(StoreError::FileDamaged);
        };
        let (nonce, sealed) = rest
            .split_first_chunk::<NONCE>()
            .ok_or(StoreError::FileDamaged)?;
        let payload = Payload {
            msg: sealed,
            aad: &bound_to(id),
        };
        self.cipher
            .decrypt(&XNonce::from(*nonce), payload)
            .map(Some)
            .map_err(|_| StoreError::FileDamaged)
    }

    /// Deletes the file of a message. One that is in use right now is deleted by
    /// a later `sweep`.
    pub fn remove(&self, id: MessageId) {
        if let Ok(path) = self.checked_path(id) {
            let _ = fs::remove_file(path);
        }
    }

    /// Deletes all files whose message is gone, and those a crash left half
    /// written. Messages can go in many ways, and no other place has to
    /// remember their files this way. Returns how many could not be deleted.
    pub fn sweep(
        &self,
        exists: impl Fn(MessageId) -> Result<bool, StoreError>,
    ) -> Result<usize, StoreError> {
        require_directory(&self.folder)?;
        let mut stuck = 0;
        for shard in fs::read_dir(&self.folder)? {
            let shard = shard?;
            // Do not follow a link to a folder outside the cache.
            if !crate::local_files::plain_directory(&shard.path())?
                || !shard.file_name().to_str().is_some_and(|name| {
                    name.len() == 2 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            {
                continue;
            }
            for file in fs::read_dir(shard.path())? {
                let file = file?;
                let path = file.path();
                let kept = match id_of(&path) {
                    Some(id) => exists(id)?,
                    // It may be on its way right now.
                    None if is_partial(&path) && file.file_type()?.is_file() => !file
                        .metadata()?
                        .modified()?
                        .elapsed()
                        .is_ok_and(|age| age >= HOUR),
                    None => true,
                };
                if !kept {
                    stuck += usize::from(fs::remove_file(&path).is_err());
                }
            }
        }
        Ok(stuck)
    }

    /// Do not traverse an existing link at either cache directory.
    fn checked_path(&self, id: MessageId) -> io::Result<PathBuf> {
        require_directory(&self.folder)?;
        let path = self.path(id);
        require_directory(path.parent().ok_or(io::ErrorKind::InvalidInput)?)?;
        Ok(path)
    }

    /// A folder with 100,000 files is slow to open, so there are 256.
    fn path(&self, id: MessageId) -> PathBuf {
        self.folder
            .join(format!("{:02x}", id.0 & 0xff))
            .join(format!("{}.{ENDING}", id.0))
    }
}

fn require_directory(path: &Path) -> io::Result<()> {
    if !crate::local_files::plain_directory(path)? {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    Ok(())
}

/// Part of what is authenticated: two files that change places are damaged.
fn bound_to(id: MessageId) -> [u8; 8] {
    id.0.to_le_bytes()
}

/// Older versions used the message number; new writers have distinct names.
fn is_partial(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "new")
        && path
            .file_stem()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.parse::<i64>().is_ok() || name.starts_with("barre-"))
}

fn id_of(path: &Path) -> Option<MessageId> {
    if path.extension()? != ENDING {
        return None;
    }
    Some(MessageId(path.file_stem()?.to_str()?.parse().ok()?))
}

#[cfg(test)]
mod tests;
