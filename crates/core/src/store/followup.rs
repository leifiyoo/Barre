//! Reminders for sent mail that nobody answered. Only this computer knows of
//! them.

use std::collections::HashSet;

use rusqlite::{Transaction, params};

use super::{Store, StoreError};
use crate::protocol::{MessageId, Row, View};

/// Whether something came after the mail `followup.message` in its
/// conversation: an answer, or the user writing again. Drafts and mail that is
/// still in the outbox do not count. The clock of the sender may be off a bit.
macro_rules! answered {
    () => {
        "EXISTS (SELECT 1 FROM message s JOIN message a
            ON a.thread = s.thread AND a.account = s.account
            WHERE s.id = followup.message AND a.id > s.id AND a.date >= s.date - 3600
                AND a.message_id IS NOT s.message_id
                AND a.id NOT IN (SELECT message FROM outgoing)
                AND EXISTS (SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
                    WHERE p.message = a.id AND f.role IS NOT '\"Drafts\"'))"
    };
}

/// The reminders that show, as lines of an inbox.
pub(super) const REMINDED: &str = concat!(
    "SELECT p.message, p.date, 1 AS seen, 0 AS flagged, followup.woke AS sort
    FROM followup JOIN placement p ON p.message = followup.message
        JOIN folder d ON d.id = p.folder
    WHERE followup.woke IS NOT NULL AND p.deleted = 0 AND d.role = '\"Sent\"' AND NOT ",
    answered!()
);

const SHOWING: &str = concat!(
    "SELECT message FROM followup WHERE woke IS NOT NULL AND NOT ",
    answered!()
);

impl Store {
    /// Asks for a reminder `days` after the mail was sent.
    pub fn remind_after(&mut self, id: MessageId, days: u16) -> Result<(), StoreError> {
        self.db
            .prepare_cached("INSERT OR REPLACE INTO followup(message, days) VALUES (?1, ?2)")?
            .execute(params![id.0, days])?;
        Ok(())
    }

    /// Shows the reminders that are due at `now`, and forgets those whose mail
    /// was answered. Returns each new one with its subject, and whether its
    /// account announces things.
    pub fn remind_due(&mut self, now: i64) -> Result<Vec<(MessageId, String, bool)>, StoreError> {
        let step = self.db.transaction()?;
        step.execute(concat!("DELETE FROM followup WHERE ", answered!()), [])?;
        let due = step
            .prepare_cached(
                "SELECT m.id, m.subject, a.notify FROM followup
                    JOIN message m ON m.id = followup.message
                    JOIN account a ON a.id = m.account
                WHERE followup.woke IS NULL AND followup.due <= ?1",
            )?
            .query_map([now], |row| {
                Ok((MessageId(row.get(0)?), row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        step.execute(
            "UPDATE followup SET woke = ?1 WHERE woke IS NULL AND due <= ?1",
            [now],
        )?;
        step.commit()?;
        Ok(due)
    }

    /// When the next one is due.
    pub fn next_reminder(&self) -> Result<Option<i64>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT min(due) FROM followup WHERE woke IS NULL")?;
        Ok(one.query_row([], |row| row.get(0))?)
    }

    pub fn forget_reminders(&mut self, ids: &[MessageId]) -> Result<(), StoreError> {
        for id in ids {
            self.db
                .prepare_cached("DELETE FROM followup WHERE message = ?1")?
                .execute([id.0])?;
        }
        Ok(())
    }

    /// Before the user archives or deletes what `view` shows. In an inbox a sent
    /// mail is only there as a reminder: that goes, and the mail stays where it
    /// is. Returns what is left to move.
    pub fn put_away(
        &mut self,
        ids: &[MessageId],
        view: &View,
    ) -> Result<Vec<MessageId>, StoreError> {
        let inbox = match view {
            View::AllInboxes => true,
            View::Folder(folder) => self.is_inbox(*folder)?,
            _ => false,
        };
        let mut left = Vec::new();
        for id in ids {
            let only_reminder = inbox
                && self
                    .db
                    .prepare_cached(
                        "SELECT 1 FROM followup WHERE message = ?1 AND woke IS NOT NULL
                            AND message NOT IN (SELECT p.message FROM placement p
                                JOIN folder f ON f.id = p.folder
                                WHERE p.deleted = 0 AND f.role = '\"Inbox\"')",
                    )?
                    .exists([id.0])?;
            if !only_reminder {
                left.push(*id);
            }
        }
        self.forget_reminders(ids)?;
        Ok(left)
    }

    /// Marks the rows whose reminder shows.
    pub(super) fn set_unanswered<'a>(
        &self,
        rows: impl Iterator<Item = &'a mut Row>,
    ) -> Result<(), StoreError> {
        let showing: HashSet<i64> = self
            .db
            .prepare_cached(SHOWING)?
            .query_map([], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for row in rows {
            row.unanswered = showing.contains(&row.id.0);
        }
        Ok(())
    }
}

/// The mail was sent, so the days count from now.
pub(super) fn start_waiting(step: &Transaction<'_>, message: i64) -> Result<(), StoreError> {
    step.prepare_cached("UPDATE followup SET due = unixepoch() + days * 86400 WHERE message = ?1")?
        .execute([message])?;
    Ok(())
}
