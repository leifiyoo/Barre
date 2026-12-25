use rusqlite::params;

use super::{Store, StoreError};
use crate::protocol::MessageId;

impl Store {
    /// Mutes or unmutes the conversations of the messages, with the mails that
    /// are still to come.
    pub fn set_muted(&self, ids: &[MessageId], on: bool) -> Result<(), StoreError> {
        let mut change = self.db.prepare_cached(match on {
            true => {
                "INSERT OR IGNORE INTO muted(thread, account)
                SELECT thread, account FROM message WHERE id = ?1"
            }
            false => "DELETE FROM muted WHERE thread = (SELECT thread FROM message WHERE id = ?1)",
        })?;
        for id in ids {
            change.execute(params![id.0])?;
        }
        Ok(())
    }
}
