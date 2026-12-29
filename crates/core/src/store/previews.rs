//! The previews of mails that were stored by an older version.

use rusqlite::params;

use super::bodies::LONGEST_PREVIEW;
use super::line::start;
use super::{Store, StoreError};
use crate::protocol::MessageId;

impl Store {
    /// Stored messages whose preview is from an older version, the newest
    /// first.
    pub fn old_previews(&self, limit: usize) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT b.message FROM body b JOIN message m ON m.id = b.message
            WHERE b.old = 1 ORDER BY m.date DESC, m.id DESC LIMIT ?1",
        )?;
        let all = all.query_map([limit], |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Changes the preview alone: what else is known about the message stays.
    /// `None` keeps the one of a mail that cannot be read any more.
    pub fn renew_preview(
        &mut self,
        id: MessageId,
        excerpt: Option<&str>,
    ) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        if let Some(excerpt) = excerpt {
            step.prepare_cached("UPDATE message SET preview = ?2 WHERE id = ?1")?
                .execute(params![id.0, start(excerpt, LONGEST_PREVIEW)])?;
        }
        step.prepare_cached("UPDATE body SET old = 0 WHERE message = ?1")?
            .execute([id.0])?;
        Ok(step.commit()?)
    }
}
