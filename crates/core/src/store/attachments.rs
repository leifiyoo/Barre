//! What is attached to the stored messages, so that the list of all files does
//! not have to read every message again.

use barre_mime::Attachment;
use rusqlite::{Connection, params};

use super::{Store, StoreError};
use crate::protocol::{AttachmentRow, MessageId};

/// The newest. More would only slow the list down.
const MOST: usize = 10_000;

/// Replaces what was known of a message.
pub(super) fn list_files(
    db: &Connection,
    message: MessageId,
    files: &[Attachment],
) -> Result<(), StoreError> {
    db.prepare_cached("DELETE FROM attachment WHERE message = ?1")?
        .execute([message.0])?;
    let mut add = db.prepare_cached(
        "INSERT OR IGNORE INTO attachment(message, part, name, mime, size)
        VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    for file in files {
        let size = i64::try_from(file.size).unwrap_or(i64::MAX);
        add.execute(params![message.0, file.part, file.name, file.mime, size])?;
    }
    Ok(())
}

impl Store {
    /// The files of all messages, newest first. Mail that was thrown away keeps
    /// its files to itself.
    pub fn attachments(&self) -> Result<Vec<AttachmentRow>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT a.message, a.part, a.name, a.mime, a.size, m.from_name, m.from_address,
                m.subject, max(p.date) AS date
            FROM attachment a JOIN message m ON m.id = a.message
                JOIN placement p ON p.message = a.message
            WHERE p.deleted = 0
                AND p.folder NOT IN (SELECT id FROM folder
                    WHERE role IN ('\"Trash\"', '\"Spam\"'))
                AND a.message NOT IN
                    (SELECT replaces FROM outgoing WHERE replaces IS NOT NULL)
            GROUP BY a.message, a.part
            ORDER BY date DESC, a.message DESC, a.part LIMIT ?1",
        )?;
        let rows = all.query_map([MOST], |row| {
            Ok(AttachmentRow {
                message: MessageId(row.get(0)?),
                part: row.get(1)?,
                name: row.get(2)?,
                mime: row.get(3)?,
                size: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
                from: row.get(5)?,
                address: row.get(6)?,
                subject: row.get(7)?,
                date: row.get(8)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Stored messages with files that are not listed yet, such as those from
    /// before there was a list. Highest id first, below `before`.
    pub fn files_unlisted(&self, before: i64, limit: usize) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT m.id FROM message m JOIN body b ON b.message = m.id
            WHERE m.id < ?1 AND m.attachments = 1 AND b.problem IS NULL
                AND NOT EXISTS (SELECT 1 FROM attachment WHERE message = m.id)
            ORDER BY m.id DESC LIMIT ?2",
        )?;
        let all = all.query_map(params![before, limit], |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Lists the files of a message that was stored before.
    pub fn set_attachments(
        &mut self,
        message: MessageId,
        files: &[Attachment],
    ) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        let known = step
            .prepare_cached("UPDATE message SET attachments = ?2 WHERE id = ?1")?
            .execute(params![message.0, !files.is_empty()])?;
        // It may have been deleted while it was read.
        if known > 0 {
            list_files(&step, message, files)?;
        }
        Ok(step.commit()?)
    }
}
