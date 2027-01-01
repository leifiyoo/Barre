//! The line that the AI wrote about a mail, for the list. Each one costs the
//! user, so this also says which mails are worth it and whether the limit that the
//! user chose is used up.

use rusqlite::{OptionalExtension, params};

use super::accounts::to_json;
use super::{Store, StoreError};
use crate::protocol::{MessageId, Role};

/// Older mail is not summed up, so that turning it on costs little.
const RECENT: i64 = 3 * 24 * 60 * 60;

impl Store {
    /// The newest mail in an inbox that is stored here and has no line yet,
    /// without those in `skip`. Unless the user wants all, only unread mail of
    /// the last days that is no newsletter. `None` once the limit is reached.
    pub fn next_to_summarize(
        &self,
        now: i64,
        skip: &[MessageId],
    ) -> Result<Option<MessageId>, StoreError> {
        let settings = self.settings()?;
        if let Some(most) = settings.summaries_a_day.most() {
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
            WHERE f.role = ?1 AND p.deleted = 0 AND m.summary IS NULL
                AND (?3 OR (p.seen = 0 AND p.date > ?2 AND coalesce(m.list, '') = ''))
                AND m.id NOT IN (SELECT value FROM json_each(?4))
            ORDER BY p.date DESC LIMIT 1",
        )?;
        let inbox = to_json(&Role::Inbox)?;
        let skip: Vec<i64> = skip.iter().map(|id| id.0).collect();
        let values = params![inbox, now - RECENT, settings.summarize_all, to_json(&skip)?];
        let id = next.query_row(values, |row| row.get(0));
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

    /// Looks again at the mails that got no line, because other rules count now.
    pub fn forget_skipped_summaries(&self) -> Result<(), StoreError> {
        self.db
            .prepare_cached(
                "UPDATE message SET summary = NULL
                WHERE summary = '' AND summarized IS NULL",
            )?
            .execute([])?;
        Ok(())
    }
}
