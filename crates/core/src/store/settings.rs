use rusqlite::OptionalExtension;

use super::accounts::to_json;
use super::{Store, StoreError};
use crate::protocol::Settings;

const SETTINGS: &str = "settings";

impl Store {
    /// The defaults if there are none yet, or if they cannot be read.
    pub fn settings(&self) -> Result<Settings, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT value FROM setting WHERE name = ?1")?;
        let text: Option<String> = one.query_row([SETTINGS], |row| row.get(0)).optional()?;
        Ok(text
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default())
    }

    pub fn set_settings(&self, settings: &Settings) -> Result<(), StoreError> {
        self.db.execute(
            "INSERT OR REPLACE INTO setting(name, value) VALUES (?1, ?2)",
            [SETTINGS, &to_json(settings)?],
        )?;
        Ok(())
    }
}
