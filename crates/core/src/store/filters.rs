//! What filters look at.

use rusqlite::{OptionalExtension, params};

use super::{Store, StoreError};
use crate::protocol::MessageId;

/// A message of an inbox, as far as a filter cares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrived {
    pub id: MessageId,
    /// Name and address.
    pub from: String,
    /// Names and addresses.
    pub to: String,
    pub subject: String,
    /// Seconds since 1970.
    pub date: i64,
}

impl Store {
    /// Those of the messages that are in an inbox.
    pub fn arrived(&self, ids: &[MessageId]) -> Result<Vec<Arrived>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT m.from_name || ' ' || m.from_address, s.recipients, m.subject, m.date
            FROM message m JOIN message_search s ON s.rowid = m.id
            WHERE m.id = ?1 AND EXISTS (SELECT 1 FROM placement p
                JOIN folder f ON f.id = p.folder
                WHERE p.message = m.id AND p.deleted = 0 AND f.role = '\"Inbox\"')",
        )?;
        let mut all = Vec::new();
        for id in ids {
            let found = one.query_row(params![id.0], |row| {
                Ok(Arrived {
                    id: *id,
                    from: row.get(0)?,
                    to: row.get(1)?,
                    subject: row.get(2)?,
                    date: row.get(3)?,
                })
            });
            all.extend(found.optional()?);
        }
        Ok(all)
    }
}
