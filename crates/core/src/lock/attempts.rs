use crate::secrets::{SecretError, SecretStore};

const NAME: &str = "unlock-attempts";
const VERSION: u8 = 1;
/// Typing mistakes that cost nothing.
const FREE: u32 = 5;
const LONGEST: u64 = 300;

/// How often a wrong passphrase was given in a row. It is kept in the keyring,
/// so that starting Barre again does not help.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Attempts {
    failed: u32,
    /// Seconds since 1970.
    last: i64,
}

impl Attempts {
    fn read(secrets: &dyn SecretStore) -> Result<Self, SecretError> {
        let read = |stored: Vec<u8>| {
            let (&[VERSION], rest) = stored.split_first_chunk()? else {
                return None;
            };
            let (failed, last) = rest.split_first_chunk()?;
            Some(Self {
                failed: u32::from_be_bytes(*failed),
                last: i64::from_be_bytes(last.try_into().ok()?),
            })
        };
        // Damaged ones start again. Locking the owner out would be worse.
        Ok(secrets.get(NAME)?.and_then(read).unwrap_or_default())
    }

    fn write(self, secrets: &dyn SecretStore) -> Result<(), SecretError> {
        let mut value = vec![VERSION];
        value.extend_from_slice(&self.failed.to_be_bytes());
        value.extend_from_slice(&self.last.to_be_bytes());
        secrets.set(NAME, &value)
    }

    /// 1 second after the fifth failure, then twice as long each time.
    fn pause(self) -> u64 {
        match self.failed.checked_sub(FREE) {
            Some(more) => 1_u64.checked_shl(more).unwrap_or(LONGEST).clamp(1, LONGEST),
            None => 0,
        }
    }
}

/// Counts a try before it happens. Ending Barre in the middle does not take it
/// back. `Err` holds the seconds that are left until the next try.
pub fn begin(secrets: &dyn SecretStore, now: i64) -> Result<Result<(), u64>, SecretError> {
    let mut attempts = Attempts::read(secrets)?;
    if now < attempts.last {
        // Somebody set the clock back. The pause starts again, so it ends.
        attempts.last = now;
        attempts.write(secrets)?;
    }
    let over = now.saturating_sub(attempts.last);
    let left = attempts
        .pause()
        .saturating_sub(u64::try_from(over).unwrap_or_default());
    if left > 0 {
        return Ok(Err(left));
    }
    attempts.failed = attempts.failed.saturating_add(1);
    attempts.last = now;
    attempts.write(secrets)?;
    Ok(Ok(()))
}

/// Seconds to wait after the try that just failed.
pub fn pause(secrets: &dyn SecretStore) -> Result<u64, SecretError> {
    Ok(Attempts::read(secrets)?.pause())
}

pub fn forget(secrets: &dyn SecretStore) -> Result<(), SecretError> {
    secrets.delete(NAME)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::MemorySecrets;

    #[test]
    fn the_pause_doubles_after_five_failures() {
        let secrets = MemorySecrets::default();
        let mut now = 1_000;
        let mut pauses = Vec::new();
        for _ in 0..16 {
            assert_eq!(begin(&secrets, now).unwrap(), Ok(()));
            let pause = pause(&secrets).unwrap();
            if pause > 1 {
                assert_eq!(begin(&secrets, now + 1).unwrap(), Err(pause - 1));
            }
            pauses.push(pause);
            now += i64::try_from(pause).unwrap();
        }
        let expected = [0, 0, 0, 0, 1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300, 300];
        assert_eq!(pauses, expected);
        forget(&secrets).unwrap();
        assert_eq!(pause(&secrets).unwrap(), 0);
    }

    #[test]
    fn a_clock_that_was_set_back_neither_helps_nor_locks_out() {
        let secrets = MemorySecrets::default();
        let attempts = Attempts {
            failed: 12,
            last: 1_000_000,
        };
        attempts.write(&secrets).unwrap();
        assert_eq!(begin(&secrets, 500).unwrap(), Err(128));
        assert_eq!(begin(&secrets, 600).unwrap(), Err(28));
        assert_eq!(begin(&secrets, 628).unwrap(), Ok(()));
    }

    #[test]
    fn strange_values_do_no_harm() {
        let secrets = MemorySecrets::default();
        for bad in [Vec::new(), vec![1; 4], vec![9; 13]] {
            secrets.set(NAME, &bad).unwrap();
            assert_eq!(pause(&secrets).unwrap(), 0);
        }
        let most = Attempts {
            failed: u32::MAX,
            last: i64::MIN,
        };
        most.write(&secrets).unwrap();
        assert_eq!(begin(&secrets, i64::MAX).unwrap(), Ok(()));
        assert_eq!(pause(&secrets).unwrap(), LONGEST);
    }
}
