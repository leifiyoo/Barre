//! The line that the AI wrote about a mail, for the list. Each one costs the
//! user, so this also says which mails are worth it and whether the limit that the
//! user chose is used up.

use std::collections::HashMap;

use rusqlite::{OptionalExtension, params};

use super::accounts::to_json;
use super::{Store, StoreError};
use crate::protocol::{MessageId, Role, Row};

/// Older mail is not summed up, so that turning it on costs little.
const RECENT: i64 = 3 * 24 * 60 * 60;

impl Store {
    /// The newest unread mail in an inbox that is stored here and has no line
    /// yet. Newsletters are left out. `None` once the user's limit is reached.
    pub fn next_to_summarize(&self, now: i64) -> Result<Option<MessageId>, StoreError> {
        if let Some(most) = self.settings()?.summaries_a_day.most() {
            let used: i64 = self
                .db
                .prepare_cached("SELECT count(*) FROM message WHERE summarized > ?1")?
                .query_row([now - 24 * 60 * 60], |row| row.get(0))?;
            if used >= most {
                return Ok(None);
            }
        }
        let mut next = self.db.prepare_cached(
            "SELECT m.id FROM placement p
                JOIN folder f ON f.id = p.folder
                JOIN message m ON m.id = p.message
                JOIN body b ON b.message = m.id AND b.problem IS NULL
            WHERE f.role = ?1 AND p.deleted = 0 AND p.seen = 0 AND p.date > ?2
                AND m.summary IS NULL AND coalesce(m.list, '') = ''
            ORDER BY p.date DESC LIMIT 1",
        )?;
        let inbox = to_json(&Role::Inbox)?;
        let id = next.query_row(params![inbox, now - RECENT], |row| row.get(0));
        Ok(id.optional()?.map(MessageId))
    }

    /// An empty `line` says that there is none to make, and costs nothing.
    pub fn set_summary(&self, id: MessageId, line: &str, now: i64) -> Result<(), StoreError> {
        let asked = (!line.is_empty()).then_some(now);
        self.db
            .prepare_cached("UPDATE message SET summary = ?2, summarized = ?3 WHERE id = ?1")?
            .execute(params![id.0, line, asked])?;
        Ok(())
    }

    /// Puts the lines in place of how the mails begin, if the user wants that.
    pub(super) fn set_summaries<'a>(
        &self,
        rows: impl Iterator<Item = &'a mut Row>,
    ) -> Result<(), StoreError> {
        if !self.settings()?.list_summaries {
            return Ok(());
        }
        let mut all = self
            .db
            .prepare_cached("SELECT id, summary FROM message WHERE summarized IS NOT NULL")?;
        let lines = all.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let lines: HashMap<i64, String> = lines.collect::<Result<_, _>>()?;
        for row in rows {
            if let Some(line) = lines.get(&row.id.0) {
                row.preview.clone_from(line);
                row.summarized = true;
            }
        }
        Ok(())
    }
}
