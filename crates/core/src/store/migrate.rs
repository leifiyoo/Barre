use rusqlite::{Connection, TransactionBehavior};

use super::StoreError;

/// Brings the database to the newest version, one step after the other. A step
/// is done completely or not at all.
pub(super) fn migrate(db: &mut Connection, versions: &[&str]) -> Result<(), StoreError> {
    loop {
        let step = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Read inside, because another window could be doing the same.
        let version: usize = step.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > versions.len() {
            return Err(StoreError::Newer);
        }
        let Some(change) = versions.get(version) else {
            return Ok(());
        };
        step.execute_batch(change)?;
        step.pragma_update(None, "user_version", version + 1)?;
        step.commit()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "CREATE TABLE note(text TEXT); INSERT INTO note VALUES ('kept')";
    const SECOND: &str = "ALTER TABLE note ADD COLUMN pinned INTEGER NOT NULL DEFAULT 1";

    #[test]
    fn an_old_database_keeps_its_data() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&mut db, &[FIRST]).unwrap();
        migrate(&mut db, &[FIRST, SECOND]).unwrap();
        migrate(&mut db, &[FIRST, SECOND]).unwrap();
        let found: (String, i64) = db
            .query_row("SELECT text, pinned FROM note", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap();
        assert_eq!(found, ("kept".into(), 1));
    }

    #[test]
    fn a_failed_step_changes_nothing() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&mut db, &[FIRST]).unwrap();
        let broken = format!("{SECOND}; CREATE TABLE note(text TEXT)");
        assert!(migrate(&mut db, &[FIRST, &broken]).is_err());
        migrate(&mut db, &[FIRST, SECOND]).unwrap();
    }

    #[test]
    fn a_database_from_a_newer_version_is_left_alone() {
        let mut db = Connection::open_in_memory().unwrap();
        migrate(&mut db, &[FIRST, SECOND]).unwrap();
        assert!(matches!(migrate(&mut db, &[FIRST]), Err(StoreError::Newer)));
    }
}
