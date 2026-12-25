use rusqlite::OptionalExtension;

use super::accounts::to_json;
use super::{Store, StoreError};
use crate::protocol::Settings;

const SETTINGS: &str = "settings";

impl Store {
    /// The defaults if there are none yet, or if they cannot be read.
    pub fn settings(&self) -> Result<Settings, StoreError> {
        Ok(self
            .setting(SETTINGS)?
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    pub fn set_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        self.set_setting(SETTINGS, &to_json(settings)?)
    }

    pub(super) fn setting(&self, name: &str) -> Result<Option<String>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT value FROM setting WHERE name = ?1")?;
        Ok(one.query_row([name], |row| row.get(0)).optional()?)
    }

    pub(super) fn drop_setting(&self, name: &str) -> Result<(), StoreError> {
        self.db
            .execute("DELETE FROM setting WHERE name = ?1", [name])?;
        Ok(())
    }

    pub(super) fn set_setting(&self, name: &str, value: &str) -> Result<(), StoreError> {
        self.db.execute(
            "INSERT OR REPLACE INTO setting(name, value) VALUES (?1, ?2)",
            [name, value],
        )?;
        Ok(())
    }
}
