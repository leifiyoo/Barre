use argon2::{Algorithm, Argon2, Block, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use secrecy::{ExposeSecret, SecretString};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::secrets::SecretError;
use crate::store::DbKey;

/// First byte of a key that a passphrase protects. The plain one has a 1.
pub const VERSION: u8 = 2;
const SALT: usize = 16;
const NONCE: usize = 24;
/// Version, salt, the three numbers of the cost and the nonce.
const HEADER: usize = 1 + SALT + 12 + NONCE;
/// The key with what proves that it was not changed.
const SEALED: usize = 32 + 16;

/// How much work one guess is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cost {
    pub memory_kib: u32,
    pub passes: u32,
    pub lanes: u32,
}

impl Default for Cost {
    /// About 0.2 seconds here, and as much memory for each guess that somebody
    /// makes with a stolen file.
    fn default() -> Self {
        Self {
            memory_kib: 64 * 1024,
            passes: 3,
            lanes: 1,
        }
    }
}

impl Cost {
    /// More than this is not from Barre. It would only fill the memory.
    const MOST: Self = Self {
        memory_kib: 1024 * 1024,
        passes: 16,
        lanes: 8,
    };

    fn params(self) -> Option<Params> {
        let fine = self.memory_kib <= Self::MOST.memory_kib
            && self.passes <= Self::MOST.passes
            && self.lanes <= Self::MOST.lanes;
        let params = Params::new(self.memory_kib, self.passes, self.lanes, Some(32));
        params.ok().filter(|_| fine)
    }
}

/// Encrypts the key with the passphrase.
pub fn wrap(key: &DbKey, passphrase: &SecretString, cost: Cost) -> Result<Vec<u8>, SecretError> {
    let mut random = [0; SALT + NONCE];
    getrandom::fill(&mut random).map_err(|_| SecretError::Random)?;
    let (salt, nonce) = random.split_at(SALT);
    let mut record = Vec::with_capacity(HEADER + SEALED);
    record.push(VERSION);
    record.extend_from_slice(salt);
    for number in [cost.memory_kib, cost.passes, cost.lanes] {
        record.extend_from_slice(&number.to_be_bytes());
    }
    record.extend_from_slice(nonce);
    let header = Header::read(&record).ok_or(SecretError::KeyDamaged)?;
    let payload = Payload {
        msg: key.as_bytes(),
        aad: &record,
    };
    let sealed = header
        .cipher(passphrase)?
        .encrypt(&header.nonce, payload)
        .map_err(|_| SecretError::KeyDamaged)?;
    record.extend_from_slice(&sealed);
    Ok(record)
}

/// `None` if it is another passphrase. A changed record looks the same.
pub fn unwrap(record: &[u8], passphrase: &SecretString) -> Result<Option<DbKey>, SecretError> {
    let (header, sealed) = parts(record).ok_or(SecretError::KeyDamaged)?;
    let read = Header::read(header).ok_or(SecretError::KeyDamaged)?;
    let payload = Payload {
        msg: sealed,
        aad: header,
    };
    let Ok(key) = read.cipher(passphrase)?.decrypt(&read.nonce, payload) else {
        return Ok(None);
    };
    let key = Zeroizing::new(key);
    let key = <&[u8; 32]>::try_from(key.as_slice()).map_err(|_| SecretError::KeyDamaged)?;
    Ok(Some(DbKey::from_bytes(key)))
}

/// Whether this can be a key that a passphrase protects.
pub fn is_wrapped(record: &[u8]) -> bool {
    parts(record).is_some_and(|(header, _)| Header::read(header).is_some())
}

fn parts(record: &[u8]) -> Option<(&[u8], &[u8])> {
    let (header, sealed) = record.split_at_checked(HEADER)?;
    (sealed.len() == SEALED).then_some((header, sealed))
}

struct Header {
    salt: [u8; SALT],
    params: Params,
    nonce: XNonce,
}

impl Header {
    fn read(bytes: &[u8]) -> Option<Self> {
        let (&[VERSION], rest) = bytes.split_first_chunk()? else {
            return None;
        };
        let (salt, rest) = rest.split_first_chunk::<SALT>()?;
        let (memory, rest) = rest.split_first_chunk()?;
        let (passes, rest) = rest.split_first_chunk()?;
        let (lanes, nonce) = rest.split_first_chunk()?;
        let cost = Cost {
            memory_kib: u32::from_be_bytes(*memory),
            passes: u32::from_be_bytes(*passes),
            lanes: u32::from_be_bytes(*lanes),
        };
        Some(Self {
            salt: *salt,
            params: cost.params()?,
            nonce: XNonce::from(<[u8; NONCE]>::try_from(nonce).ok()?),
        })
    }

    /// Takes as long as the cost says.
    fn cipher(&self, passphrase: &SecretString) -> Result<XChaCha20Poly1305, SecretError> {
        // Another keyboard can type the same letter in another way.
        let given = passphrase.expose_secret();
        // Longer than any normal form of it, because growing leaves copies.
        let mut text = Zeroizing::new(String::with_capacity(given.len() * 4));
        text.extend(given.nfc());
        let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, self.params.clone());
        // Our own memory, so that it is wiped afterwards.
        let mut memory = Zeroizing::new(vec![Block::default(); self.params.block_count()]);
        let mut key = Zeroizing::new([0; 32]);
        argon
            .hash_password_into_with_memory(
                text.as_bytes(),
                &self.salt,
                key.as_mut_slice(),
                memory.as_mut_slice(),
            )
            .map_err(|_| SecretError::KeyDamaged)?;
        XChaCha20Poly1305::new_from_slice(key.as_slice()).map_err(|_| SecretError::KeyDamaged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock::tests::{CHEAP, secret};

    fn key() -> DbKey {
        DbKey::from_bytes(&[7; 32])
    }

    #[test]
    fn only_the_right_passphrase_gives_the_key_back() {
        let record = wrap(&key(), &secret("grüße an alle"), CHEAP).unwrap();
        let open = |given: &str| unwrap(&record, &secret(given)).unwrap();
        assert_eq!(open("grüße an alle").unwrap().as_bytes(), key().as_bytes());
        for wrong in ["", "grüße an all", "Grüße an alle", "grüße an alle "] {
            assert!(open(wrong).is_none(), "{wrong}");
        }
        // The same letters, but the dots of the u come after it.
        assert!(open("gru\u{308}ße an alle").is_some());
    }

    #[test]
    fn the_same_passphrase_never_gives_the_same_record() {
        let one = || wrap(&key(), &secret("grüße an alle"), CHEAP).unwrap();
        let (first, second) = (one(), one());
        assert_ne!(first[1..17], second[1..17]);
        assert_ne!(first[HEADER..], second[HEADER..]);
        let plain = |record: &[u8]| record.windows(32).any(|part| part == [7; 32]);
        assert!(!plain(&first));
    }

    #[test]
    fn no_changed_byte_opens() {
        let record = wrap(&key(), &secret("grüße an alle"), CHEAP).unwrap();
        for place in 0..record.len() {
            let mut changed = record.clone();
            changed[place] ^= 1;
            let opened = unwrap(&changed, &secret("grüße an alle"));
            assert!(!matches!(opened, Ok(Some(_))), "byte {place}");
        }
    }

    #[test]
    fn a_record_of_the_wrong_form_is_damaged() {
        let record = wrap(&key(), &secret("grüße an alle"), CHEAP).unwrap();
        let mut huge = record.clone();
        huge[17..21].copy_from_slice(&u32::MAX.to_be_bytes());
        let mut slow = record.clone();
        slow[21..25].copy_from_slice(&u32::MAX.to_be_bytes());
        let short = record[..record.len() - 1].to_vec();
        let long = [record, vec![0]].concat();
        for bad in [huge, slow, short, long, vec![VERSION], Vec::new()] {
            assert!(!is_wrapped(&bad));
            let opened = unwrap(&bad, &secret("grüße an alle"));
            assert!(matches!(opened, Err(SecretError::KeyDamaged)));
        }
    }

    #[test]
    fn a_guess_costs_what_was_promised() {
        let cost = Cost::default();
        assert_eq!((cost.memory_kib, cost.passes), (65_536, 3));
        let record = wrap(&key(), &secret("grüße an alle"), cost).unwrap();
        assert_eq!(record.len(), 101);
        assert!(unwrap(&record, &secret("grüße an alle")).unwrap().is_some());
    }
}
