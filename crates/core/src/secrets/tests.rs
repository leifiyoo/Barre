use super::*;
use crate::lock::load_or_create_db_key;

const DB_KEY: &str = "database-key";

/// A keyring that is locked or missing.
struct Missing;

impl SecretStore for Missing {
    fn get(&self, _: &str) -> Result<Option<Vec<u8>>, SecretError> {
        Err(SecretError::Unavailable)
    }
    fn set(&self, _: &str, _: &[u8]) -> Result<(), SecretError> {
        panic!("nothing may be written to an unavailable keyring")
    }
    fn delete(&self, _: &str) -> Result<(), SecretError> {
        panic!("nothing may be deleted from an unavailable keyring")
    }
}

#[test]
fn the_first_call_creates_a_key_and_the_second_returns_it() {
    let secrets = MemorySecrets::default();
    let first = load_or_create_db_key(&secrets, false).unwrap();
    let second = load_or_create_db_key(&secrets, true).unwrap();
    assert_eq!(first.as_bytes(), second.as_bytes());
}

#[test]
fn the_stored_value_is_a_version_byte_and_the_key() {
    let secrets = MemorySecrets::default();
    let key = load_or_create_db_key(&secrets, false).unwrap();
    let stored = secrets.get(DB_KEY).unwrap().unwrap();
    assert_eq!(stored.len(), 33);
    assert_eq!(stored[0], 1);
    assert_eq!(&stored[1..], key.as_bytes());
}

#[test]
fn a_database_without_its_key_never_gets_a_new_one() {
    let secrets = MemorySecrets::default();
    assert!(matches!(
        load_or_create_db_key(&secrets, true),
        Err(SecretError::KeyMissing)
    ));
    assert_eq!(secrets.get(DB_KEY).unwrap(), None);
}

#[test]
fn a_damaged_or_newer_key_is_reported_and_stays() {
    let mut newer = vec![7; 33];
    newer[0] = 3;
    for value in [vec![1; 5], newer, Vec::new()] {
        for database_exists in [true, false] {
            let secrets = MemorySecrets::default();
            secrets.set(DB_KEY, &value).unwrap();
            assert!(matches!(
                load_or_create_db_key(&secrets, database_exists),
                Err(SecretError::KeyDamaged)
            ));
            assert_eq!(secrets.get(DB_KEY).unwrap(), Some(value.clone()));
        }
    }
}

#[test]
fn an_unavailable_keyring_is_reported_and_nothing_is_written() {
    assert!(matches!(
        load_or_create_db_key(&Missing, false),
        Err(SecretError::Unavailable)
    ));
}

#[test]
fn deleting_twice_is_fine() {
    let secrets = MemorySecrets::default();
    secrets.set("a", b"1").unwrap();
    secrets.delete("a").unwrap();
    secrets.delete("a").unwrap();
    assert_eq!(secrets.get("a").unwrap(), None);
}
