use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use zeroize::Zeroizing;

use super::{SecretError, SecretStore};

/// Secrets that vanish with the process. For demo mode and tests.
#[derive(Default)]
pub struct MemorySecrets(Mutex<HashMap<String, Zeroizing<Vec<u8>>>>);

impl MemorySecrets {
    fn entries(&self) -> MutexGuard<'_, HashMap<String, Zeroizing<Vec<u8>>>> {
        // A panic elsewhere cannot leave the map half written.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SecretStore for MemorySecrets {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, SecretError> {
        Ok(self.entries().get(name).map(|value| value.to_vec()))
    }

    fn set(&self, name: &str, value: &[u8]) -> Result<(), SecretError> {
        self.entries()
            .insert(name.to_owned(), Zeroizing::new(value.to_vec()));
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<(), SecretError> {
        self.entries().remove(name);
        Ok(())
    }
}
