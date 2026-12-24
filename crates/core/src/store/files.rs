use std::fs::{self, File};
use std::io::{self, Write};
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
        Ok(Self { folder, cipher })
    }

    pub fn delete_all(folder: &Path) -> Result<(), StoreError> {
        super::delete(|| fs::remove_dir_all(folder))
    }

    pub fn write(&self, id: MessageId, raw: &[u8]) -> Result<(), StoreError> {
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
        let path = self.path(id);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        // A crash leaves the old file or the new one, never half of it.
        let half = path.with_extension("new");
        let written = File::create(&half).and_then(|mut file| {
            file.write_all(&[VERSION])?;
            file.write_all(&nonce)?;
            file.write_all(&sealed)?;
            file.sync_all()
        });
        let written = written.and_then(|()| fs::rename(&half, &path));
        if written.is_err() {
            // On a full disk, every byte counts.
            let _ = fs::remove_file(&half);
        }
        Ok(written?)
    }

    /// `None` if there is no file.
    pub fn read(&self, id: MessageId) -> Result<Option<Vec<u8>>, StoreError> {
        let bytes = match fs::read(self.path(id)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            bytes => bytes?,
        };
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
        let _ = fs::remove_file(self.path(id));
    }

    /// Deletes all files whose message is gone, and those a crash left half
    /// written. Messages can go in many ways, and no other place has to
    /// remember their files this way. Returns how many could not be deleted.
    pub fn sweep(
        &self,
        exists: impl Fn(MessageId) -> Result<bool, StoreError>,
    ) -> Result<usize, StoreError> {
        let mut stuck = 0;
        for shard in fs::read_dir(&self.folder)? {
            let shard = shard?.path();
            if !shard.is_dir() {
                continue;
            }
            for file in fs::read_dir(&shard)? {
                let file = file?;
                let path = file.path();
                let kept = match id_of(&path) {
                    Some(id) => exists(id)?,
                    // It may be on its way right now.
                    None => file
                        .metadata()?
                        .modified()?
                        .elapsed()
                        .is_ok_and(|age| age < HOUR),
                };
                if !kept {
                    stuck += usize::from(fs::remove_file(&path).is_err());
                }
            }
        }
        Ok(stuck)
    }

    /// A folder with 100,000 files is slow to open, so there are 256.
    fn path(&self, id: MessageId) -> PathBuf {
        self.folder
            .join(format!("{:02x}", id.0 & 0xff))
            .join(format!("{}.{ENDING}", id.0))
    }
}

/// Part of what is authenticated: two files that change places are damaged.
fn bound_to(id: MessageId) -> [u8; 8] {
    id.0.to_le_bytes()
}

fn id_of(path: &Path) -> Option<MessageId> {
    if path.extension()? != ENDING {
        return None;
    }
    Some(MessageId(path.file_stem()?.to_str()?.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIL: &[u8] = b"Subject: The meeting is in room 17\r\n\r\nBring the keys.";

    fn files(folder: &Path, key: u8) -> MailFiles {
        MailFiles::new(folder.into(), &DbKey::from_bytes(&[key; 32])).unwrap()
    }

    #[test]
    fn a_message_that_cannot_be_written_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let files = files(dir.path(), 1);
        // No file can take the place of a folder.
        fs::create_dir_all(files.path(MessageId(7))).unwrap();
        files.write(MessageId(7), MAIL).unwrap_err();
        assert!(!files.path(MessageId(7)).with_extension("new").exists());
    }

    #[test]
    fn a_message_comes_back_and_is_not_readable_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let files = files(dir.path(), 1);
        files.write(MessageId(7), b"old").unwrap();
        files.write(MessageId(7), MAIL).unwrap();
        assert_eq!(files.read(MessageId(7)).unwrap().unwrap(), MAIL);
        assert!(files.read(MessageId(8)).unwrap().is_none());
        let on_disk = fs::read(files.path(MessageId(7))).unwrap();
        for word in [&b"meeting"[..], b"keys", b"Subject"] {
            assert!(!on_disk.windows(word.len()).any(|part| part == word));
        }
    }

    #[test]
    fn a_changed_byte_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let files = files(dir.path(), 1);
        files.write(MessageId(7), MAIL).unwrap();
        let path = files.path(MessageId(7));
        let good = fs::read(&path).unwrap();
        for at in [0, 5, 40, good.len() - 1] {
            let mut bad = good.clone();
            bad[at] ^= 1;
            fs::write(&path, bad).unwrap();
            let error = files.read(MessageId(7)).unwrap_err();
            assert!(matches!(error, StoreError::FileDamaged), "byte {at}");
        }
        for length in [0, 1, 20, 30] {
            fs::write(&path, &good[..length]).unwrap();
            assert!(files.read(MessageId(7)).is_err(), "length {length}");
        }
    }

    #[test]
    fn a_file_belongs_to_one_message_and_one_key() {
        let dir = tempfile::tempdir().unwrap();
        let mine = files(dir.path(), 1);
        mine.write(MessageId(7), MAIL).unwrap();
        fs::create_dir_all(mine.path(MessageId(8)).parent().unwrap()).unwrap();
        fs::copy(mine.path(MessageId(7)), mine.path(MessageId(8))).unwrap();
        assert!(mine.read(MessageId(8)).is_err());
        assert!(files(dir.path(), 2).read(MessageId(7)).is_err());
    }
}
