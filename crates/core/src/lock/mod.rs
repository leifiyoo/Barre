//! The passphrase that protects the database key.
//!
//! The key has two places in the keyring. A new form is written to the free
//! place, read back, and only then the old one is deleted. So whenever Barre
//! ends in between, one of them is whole.

mod attempts;
#[cfg(test)]
pub(crate) mod tests;
mod wrap;

use secrecy::SecretString;
use thiserror::Error;
use zeroize::Zeroizing;

use crate::secrets::{SecretError, SecretStore};
use crate::store::DbKey;
pub use wrap::Cost;

const PLACES: [&str; 2] = ["database-key", "database-key-2"];
/// First byte of a key without a passphrase.
const PLAIN: u8 = 1;

/// Why Barre stays locked.
#[derive(Debug, Error)]
pub enum UnlockError {
    /// With the seconds until the next try.
    #[error("Wrong passphrase.")]
    Wrong(u64),
    /// Not looked at, because the last pause is not over.
    #[error("Too many wrong passphrases.")]
    TooSoon(u64),
    #[error(transparent)]
    Secret(#[from] SecretError),
}

/// What the keyring has.
enum Stored {
    Nothing,
    Plain(DbKey),
    /// With their places. Two are left if Barre ended while the passphrase was
    /// changed. Then both open.
    Wrapped(Vec<(&'static str, Vec<u8>)>),
}

fn stored(secrets: &dyn SecretStore) -> Result<Stored, SecretError> {
    let mut wrapped = Vec::new();
    let mut plain = None;
    let mut damaged = false;
    for place in PLACES {
        let Some(value) = secrets.get(place)?.map(Zeroizing::new) else {
            continue;
        };
        match value.as_slice() {
            [PLAIN, key @ ..] if key.len() == 32 => {
                plain = <&[u8; 32]>::try_from(key).ok().map(DbKey::from_bytes);
            }
            record if wrap::is_wrapped(record) => wrapped.push((place, record.to_vec())),
            _ => damaged = true,
        }
    }
    match (plain, wrapped.is_empty()) {
        // The other one is from a passphrase that was not set completely, or
        // that was removed.
        (Some(key), _) => Ok(Stored::Plain(key)),
        (None, false) => Ok(Stored::Wrapped(wrapped)),
        (None, true) if damaged => Err(SecretError::KeyDamaged),
        (None, true) => Ok(Stored::Nothing),
    }
}

/// Reads the database key, or creates it on the first start.
///
/// If a database exists but its key is gone, a new key would never open it.
/// That is an error, so the caller can offer to start over. Call it only while
/// holding the lock that `Store::open_with_keyring` takes.
pub(crate) fn load_or_create_db_key(
    secrets: &dyn SecretStore,
    database_exists: bool,
) -> Result<DbKey, SecretError> {
    match stored(secrets)? {
        Stored::Plain(key) => Ok(key),
        Stored::Wrapped(_) => Err(SecretError::Locked),
        Stored::Nothing if database_exists => Err(SecretError::KeyMissing),
        Stored::Nothing => {
            let key = DbKey::generate().map_err(|_| SecretError::Random)?;
            secrets.set(PLACES[0], &plain(&key))?;
            Ok(key)
        }
    }
}

/// Whether the key needs a passphrase.
pub fn is_locked(secrets: &dyn SecretStore) -> Result<bool, SecretError> {
    Ok(matches!(stored(secrets)?, Stored::Wrapped(_)))
}

/// Sets the first passphrase or another one.
pub fn set_passphrase(
    secrets: &dyn SecretStore,
    key: &DbKey,
    new: &SecretString,
    cost: Cost,
) -> Result<(), SecretError> {
    let record = wrap::wrap(key, new, cost)?;
    replace(secrets, &record)?;
    attempts::forget(secrets)
}

/// Turns the app lock off. It asks for the passphrase, or whoever sits at an
/// unlocked computer could take the lock away. A wrong one counts as a wrong
/// try to unlock. `now` is in seconds.
pub fn remove_passphrase(
    secrets: &dyn SecretStore,
    key: &DbKey,
    current: &SecretString,
    now: i64,
) -> Result<(), UnlockError> {
    if is_locked(secrets)? {
        unlock(secrets, current, now)?;
    }
    replace(secrets, &plain(key))?;
    Ok(attempts::forget(secrets)?)
}

/// Blocks for as long as the cost of a guess is. `now` is in seconds.
pub fn unlock(
    secrets: &dyn SecretStore,
    given: &SecretString,
    now: i64,
) -> Result<DbKey, UnlockError> {
    let records = match stored(secrets)? {
        Stored::Plain(key) => return Ok(key),
        Stored::Wrapped(records) => records,
        Stored::Nothing => return Err(SecretError::KeyMissing.into()),
    };
    attempts::begin(secrets, now)?.map_err(UnlockError::TooSoon)?;
    for (place, record) in &records {
        if let Some(key) = wrap::unwrap(record, given)? {
            // The one that opened is the passphrase from now on. If the other
            // one stays, or the count, the next time takes care of it.
            for (other, _) in records.iter().filter(|(other, _)| other != place) {
                let _ = secrets.delete(other);
            }
            let _ = attempts::forget(secrets);
            return Ok(key);
        }
    }
    Err(UnlockError::Wrong(attempts::pause(secrets)?))
}

/// Whatever the key opened can never be read again.
pub(crate) fn forget_key(secrets: &dyn SecretStore) -> Result<(), SecretError> {
    for place in PLACES {
        secrets.delete(place)?;
    }
    attempts::forget(secrets)
}

fn plain(key: &DbKey) -> Zeroizing<Vec<u8>> {
    let mut value = Zeroizing::new(Vec::with_capacity(33));
    value.push(PLAIN);
    value.extend_from_slice(key.as_bytes());
    value
}

/// Writes before it deletes.
fn replace(secrets: &dyn SecretStore, value: &[u8]) -> Result<(), SecretError> {
    let [first, second] = PLACES;
    // Both are taken if Barre ended in the middle the last time. The plain key
    // counts then, so the other place is free.
    let first_counts = match stored(secrets)? {
        Stored::Nothing => false,
        Stored::Plain(_) => secrets
            .get(first)?
            .map(Zeroizing::new)
            .is_some_and(|value| value.first() == Some(&PLAIN)),
        Stored::Wrapped(records) => records.iter().any(|(place, _)| *place == first),
    };
    let (old, new) = match first_counts {
        true => (first, second),
        false => (second, first),
    };
    secrets.set(new, value)?;
    let read = secrets.get(new)?.map(Zeroizing::new);
    if read.is_none_or(|read| read.as_slice() != value) {
        return Err(SecretError::Unavailable);
    }
    secrets.delete(old)
}
