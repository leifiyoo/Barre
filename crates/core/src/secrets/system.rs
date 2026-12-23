use keyring::v1::{Entry, Error};

use super::{SecretError, SecretStore};

/// The keyring of the operating system. On Windows, the Credential Manager.
pub struct SystemSecrets {
    service: String,
}

impl SystemSecrets {
    pub fn new() -> Self {
        Self {
            service: "barre".into(),
        }
    }

    fn entry(&self, name: &str) -> Result<Entry, SecretError> {
        Entry::new(&self.service, name).map_err(|_| SecretError::Unavailable)
    }
}

impl Default for SystemSecrets {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretStore for SystemSecrets {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, SecretError> {
        match self.entry(name)?.get_secret() {
            Ok(value) => Ok(Some(value)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(SecretError::Unavailable),
        }
    }

    fn set(&self, name: &str, value: &[u8]) -> Result<(), SecretError> {
        self.entry(name)?
            .set_secret(value)
            .map_err(|_| SecretError::Unavailable)
    }

    fn delete(&self, name: &str) -> Result<(), SecretError> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(_) => Err(SecretError::Unavailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Touches the real keyring of whoever runs it, so it only runs on request:
    /// `cargo test -p barre-core -- --ignored system_keyring`.
    #[test]
    #[ignore = "writes to the real system keyring"]
    fn system_keyring_round_trip() {
        let secrets = SystemSecrets {
            service: "barre-test".into(),
        };
        let value = [0, 1, 255, 13, 10];
        secrets.set("round-trip", &value).unwrap();
        let read = secrets.get("round-trip");
        secrets.delete("round-trip").unwrap();
        assert_eq!(read.unwrap().as_deref(), Some(value.as_slice()));
        assert_eq!(secrets.get("round-trip").unwrap(), None);
    }
}
