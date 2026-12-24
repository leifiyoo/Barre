//! Small secrets, such as the database key, kept in the system keyring.

mod memory;
mod system;
#[cfg(test)]
mod tests;

pub use memory::MemorySecrets;
pub use system::SystemSecrets;

use thiserror::Error;
use zeroize::Zeroizing;

use crate::store::DbKey;

const DB_KEY: &str = "database-key";
/// First byte of the stored key, so a later format can be told apart.
const DB_KEY_VERSION: u8 = 1;

/// Why a secret could not be read. Each message can be shown as it is.
#[derive(Debug, Error)]
pub enum SecretError {
    #[error("The system keyring is not available. Unlock it or sign in again, then retry.")]
    Unavailable,
    #[error(
        "The key for the mail database is missing from the system keyring. \
         The database was left as it is."
    )]
    KeyMissing,
    #[error(
        "The key for the mail database in the system keyring is damaged or from a newer \
         version of Barre. Nothing was changed."
    )]
    KeyDamaged,
    #[error("The system did not provide random numbers for a new key.")]
    Random,
}

/// A place that keeps named secrets.
pub trait SecretStore: Send + Sync {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, SecretError>;
    fn set(&self, name: &str, value: &[u8]) -> Result<(), SecretError>;
    /// Deleting a secret that is not there succeeds.
    fn delete(&self, name: &str) -> Result<(), SecretError>;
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
    if let Some(stored) = secrets.get(DB_KEY)?.map(Zeroizing::new) {
        let [DB_KEY_VERSION, key @ ..] = stored.as_slice() else {
            return Err(SecretError::KeyDamaged);
        };
        let key = <&[u8; 32]>::try_from(key).map_err(|_| SecretError::KeyDamaged)?;
        return Ok(DbKey::from_bytes(key));
    }
    if database_exists {
        return Err(SecretError::KeyMissing);
    }
    let key = DbKey::generate().map_err(|_| SecretError::Random)?;
    let mut value = Zeroizing::new([DB_KEY_VERSION; 33]);
    value[1..].copy_from_slice(key.as_bytes());
    secrets.set(DB_KEY, value.as_slice())?;
    Ok(key)
}

/// Whatever that key opened can never be read again.
pub(crate) fn forget_key(secrets: &dyn SecretStore) -> Result<(), SecretError> {
    secrets.delete(DB_KEY)
}
