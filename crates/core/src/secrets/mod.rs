//! Small secrets, such as the database key, kept in the system keyring.

mod memory;
mod system;
#[cfg(test)]
mod tests;

pub use memory::MemorySecrets;
pub use system::SystemSecrets;

use thiserror::Error;

/// Why a secret could not be read. Each message can be shown as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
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
    #[error("Barre is locked.")]
    Locked,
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
