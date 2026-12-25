//! Mail that was put away until later. Only this computer knows: the server
//! keeps it in the inbox.

use std::collections::HashMap;

use rusqlite::{Transaction, params};

use super::{Store, StoreError};
use crate::protocol::{MessageId, Row};

/// Messages that are in an inbox now.
const IN_INBOX: &str = "SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
    WHERE p.message = ?1 AND p.deleted = 0 AND f.role = '\"Inbox\"'";

impl Store {
    /// Puts messages of an inbox away until `due`. Returns those that were
    /// there.
    pub fn snooze(&mut self, ids: &[MessageId], due: i64) -> Result<Vec<MessageId>, StoreError> {
        let step = self.db.transaction()?;
        let mut snoozed = Vec::new();
        for id in ids {
            if step.prepare_cached(IN_INBOX)?.exists([id.0])? {
                step.prepare_cached(
                    "INSERT OR REPLACE INTO snooze(message, due, woke) VALUES (?1, ?2, NULL)",
                )?
                .execute(params![id.0, due])?;
                snoozed.push(*id);
            }
        }
        step.commit()?;
        Ok(snoozed)
    }

    /// As if they had never been put away.
    pub fn unsnooze(&mut self, ids: &[MessageId]) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for id in ids {
            forget(&step, id.0)?;
        }
        Ok(step.commit()?)
    }

    /// Wakes what is due at `now`. Returns what is back in an inbox.
    pub fn wake_due(&mut self, now: i64) -> Result<Vec<MessageId>, StoreError> {
        let step = self.db.transaction()?;
        let due: Vec<i64> = step
            .prepare_cached("SELECT message FROM snooze WHERE woke IS NULL AND due <= ?1")?
            .query_map([now], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let woken = wake(&step, &due, now)?;
        step.commit()?;
        Ok(woken)
    }

    /// Wakes these, whatever their time.
    pub fn wake(&mut self, ids: &[MessageId], now: i64) -> Result<Vec<MessageId>, StoreError> {
        let step = self.db.transaction()?;
        let ids: Vec<_> = ids.iter().map(|id| id.0).collect();
        let woken = wake(&step, &ids, now)?;
        step.commit()?;
        Ok(woken)
    }

    /// Wakes the conversations that got one of these new messages.
    pub fn wake_answered(&mut self, new: &[MessageId], now: i64) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for id in new {
            let asleep: Vec<i64> = step
                .prepare_cached(
                    "SELECT s.message FROM snooze s JOIN message m ON m.id = s.message
                    WHERE s.woke IS NULL AND s.message <> ?1
                        AND m.thread = (SELECT thread FROM message WHERE id = ?1)",
                )?
                .query_map([id.0], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            wake(&step, &asleep, now)?;
        }
        Ok(step.commit()?)
    }

    /// When the next one is due.
    pub fn next_wake(&self) -> Result<Option<i64>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT min(due) FROM snooze WHERE woke IS NULL")?;
        Ok(one.query_row([], |row| row.get(0))?)
    }

    /// Whether the inbox has to sort by wake times.
    pub(super) fn any_woken(&self) -> Result<bool, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT 1 FROM snooze WHERE woke IS NOT NULL LIMIT 1")?;
        Ok(one.exists([])?)
    }

    /// Writes into each row when it wakes.
    pub(super) fn set_wake_times<'a>(
        &self,
        rows: impl Iterator<Item = &'a mut Row>,
    ) -> Result<(), StoreError> {
        let due: HashMap<i64, i64> = self
            .db
            .prepare_cached("SELECT message, due FROM snooze WHERE woke IS NULL")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        for row in rows {
            row.wakes = due.get(&row.id.0).copied();
        }
        Ok(())
    }
}

/// A message that left the inbox in the meantime is only forgotten.
fn wake(step: &Transaction<'_>, ids: &[i64], now: i64) -> Result<Vec<MessageId>, StoreError> {
    let mut woken = Vec::new();
    for id in ids {
        if step.prepare_cached(IN_INBOX)?.exists([*id])? {
            let changed = step
                .prepare_cached(
                    "UPDATE snooze SET woke = ?2 WHERE message = ?1 AND woke IS NULL",
                )?
                .execute(params![id, now])?;
            woken.extend((changed > 0).then_some(MessageId(*id)));
        } else {
            forget(step, *id)?;
        }
    }
    Ok(woken)
}

pub(super) fn forget(step: &Transaction<'_>, message: i64) -> Result<(), StoreError> {
    step.prepare_cached("DELETE FROM snooze WHERE message = ?1")?
        .execute([message])?;
    Ok(())
}
