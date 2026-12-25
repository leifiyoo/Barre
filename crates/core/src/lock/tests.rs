use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::secrets::MemorySecrets;

/// A real guess takes 0.2 seconds, which adds up in tests.
pub const CHEAP: Cost = Cost {
    memory_kib: 8,
    passes: 1,
    lanes: 1,
};

pub fn secret(text: &str) -> SecretString {
    SecretString::from(text)
}

/// The keyring stops working after some changes, as if Barre ended there.
struct Ends {
    secrets: MemorySecrets,
    left: AtomicUsize,
}

impl Ends {
    fn change(&self) -> Result<(), SecretError> {
        let left = self.left.load(Ordering::Relaxed);
        self.left.store(left.saturating_sub(1), Ordering::Relaxed);
        match left {
            0 => Err(SecretError::Unavailable),
            _ => Ok(()),
        }
    }
}

impl SecretStore for Ends {
    fn get(&self, name: &str) -> Result<Option<Vec<u8>>, SecretError> {
        self.secrets.get(name)
    }
    fn set(&self, name: &str, value: &[u8]) -> Result<(), SecretError> {
        self.change()?;
        self.secrets.set(name, value)
    }
    fn delete(&self, name: &str) -> Result<(), SecretError> {
        self.change()?;
        self.secrets.delete(name)
    }
}

fn opens(secrets: &dyn SecretStore, given: &str, key: &DbKey) -> bool {
    match unlock(secrets, &secret(given), 0) {
        Ok(opened) => opened.as_bytes() == key.as_bytes(),
        Err(_) => false,
    }
}

fn taken(secrets: &dyn SecretStore) -> usize {
    let places = PLACES.iter();
    places
        .filter(|place| secrets.get(place).unwrap().is_some())
        .count()
}

#[test]
fn a_passphrase_is_set_changed_and_removed() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    assert!(!is_locked(&secrets).unwrap());
    for passphrase in ["the first one", "the second one", "the third one"] {
        set_passphrase(&secrets, &key, &secret(passphrase), CHEAP).unwrap();
        assert!(is_locked(&secrets).unwrap());
        assert_eq!(taken(&secrets), 1);
        assert!(matches!(
            load_or_create_db_key(&secrets, true),
            Err(SecretError::Locked)
        ));
        assert!(opens(&secrets, passphrase, &key));
    }
    assert!(!opens(&secrets, "the first one", &key));
    remove_passphrase(&secrets, &key, &secret("the third one"), 0).unwrap();
    assert_eq!(taken(&secrets), 1);
    let again = load_or_create_db_key(&secrets, true).unwrap();
    assert_eq!(again.as_bytes(), key.as_bytes());
}

/// Barre can end after each change. The key is never lost, and it is protected
/// by the old or the new passphrase.
#[test]
fn ending_in_the_middle_never_loses_the_key() {
    let steps: [(&str, Option<&str>, Option<&str>); 3] = [
        ("set", None, Some("the new one")),
        ("change", Some("the old one"), Some("the new one")),
        ("remove", Some("the old one"), None),
    ];
    for (what, old, new) in steps {
        // Removing writes more than setting, as it checks the passphrase.
        for left in 0..7 {
            let ends = Ends {
                secrets: MemorySecrets::default(),
                left: AtomicUsize::new(usize::MAX),
            };
            let key = load_or_create_db_key(&ends, false).unwrap();
            let change = |to: Option<&str>| match to {
                Some(new) => set_passphrase(&ends, &key, &secret(new), CHEAP).map_err(drop),
                None => remove_passphrase(&ends, &key, &secret("the old one"), 0).map_err(drop),
            };
            if old.is_some() {
                change(old).unwrap();
            }
            ends.left.store(left, Ordering::Relaxed);
            let _ = change(new);
            ends.left.store(usize::MAX, Ordering::Relaxed);

            let place = format!("{what}, {left} changes");
            if is_locked(&ends).unwrap() {
                let fits = |one: Option<&str>| one.is_some_and(|one| opens(&ends, one, &key));
                assert!(fits(new) || fits(old), "{place}");
            } else {
                assert!(old.is_none() || new.is_none(), "{place}");
                let read = load_or_create_db_key(&ends, true).unwrap();
                assert_eq!(read.as_bytes(), key.as_bytes(), "{place}");
            }
            // The next change cleans up what was left.
            set_passphrase(&ends, &key, &secret("the last one"), CHEAP).unwrap();
            assert_eq!(taken(&ends), 1, "{place}");
            assert!(opens(&ends, "the last one", &key), "{place}");
        }
    }
}

#[test]
fn after_a_change_was_cut_off_the_first_that_opens_stays() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    for (place, passphrase) in PLACES.iter().zip(["the old one", "the new one"]) {
        let record = wrap::wrap(&key, &secret(passphrase), CHEAP).unwrap();
        secrets.set(place, &record).unwrap();
    }
    assert!(opens(&secrets, "the new one", &key));
    assert!(!opens(&secrets, "the old one", &key));
    assert_eq!(taken(&secrets), 1);
}

#[test]
fn guessing_gets_slower_and_the_right_one_starts_over() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    set_passphrase(&secrets, &key, &secret("the right one"), CHEAP).unwrap();
    let guess = |given: &str, now| unlock(&secrets, &secret(given), now);
    for _ in 0..4 {
        assert!(matches!(guess("wrong", 10), Err(UnlockError::Wrong(0))));
    }
    assert!(matches!(guess("wrong", 10), Err(UnlockError::Wrong(1))));
    // Not even the right one, or it could be told from the answer.
    assert!(matches!(
        guess("the right one", 10),
        Err(UnlockError::TooSoon(1))
    ));
    assert!(matches!(guess("wrong", 11), Err(UnlockError::Wrong(2))));
    assert!(guess("the right one", 13).is_ok());
    assert!(matches!(guess("wrong", 13), Err(UnlockError::Wrong(0))));
}

#[test]
fn only_the_passphrase_turns_the_lock_off() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    set_passphrase(&secrets, &key, &secret("the right one"), CHEAP).unwrap();
    let off = |given: &str, now| remove_passphrase(&secrets, &key, &secret(given), now);
    for _ in 0..4 {
        assert!(matches!(off("wrong", 10), Err(UnlockError::Wrong(0))));
    }
    assert!(matches!(off("wrong", 10), Err(UnlockError::Wrong(1))));
    assert!(matches!(
        off("the right one", 10),
        Err(UnlockError::TooSoon(1))
    ));
    assert!(is_locked(&secrets).unwrap());
    assert!(off("the right one", 11).is_ok());
    assert!(!is_locked(&secrets).unwrap());
    assert!(secrets.get("unlock-attempts").unwrap().is_none());
}

#[test]
fn forgetting_leaves_nothing() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    set_passphrase(&secrets, &key, &secret("the right one"), CHEAP).unwrap();
    let _ = unlock(&secrets, &secret("wrong"), 0);
    forget_key(&secrets).unwrap();
    assert_eq!(taken(&secrets), 0);
    assert!(secrets.get("unlock-attempts").unwrap().is_none());
}
