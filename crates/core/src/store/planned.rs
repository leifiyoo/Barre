//! Mails that wait in the outbox for the time that the user chose.

use rusqlite::{OptionalExtension, params};

use super::written::{drop_written, place_in_drafts};
use super::{Store, StoreError};
use crate::protocol::MessageId;

impl Store {
    /// The time that the mail was queued for is one that the user chose.
    pub fn plan(&self, id: MessageId) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET planned = due WHERE message = ?1",
            [id.0],
        )?;
        Ok(())
    }

    /// The mails that wait, with the chosen times.
    pub fn planned(&self) -> Result<Vec<(MessageId, i64)>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT message, planned FROM outgoing
            WHERE state = 'Waiting' AND planned > 0 ORDER BY planned, message",
        )?;
        let all = all.query_map([], |row| Ok((MessageId(row.get(0)?), row.get(1)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Back into the drafts. The server gets the draft when it is `due`. False
    /// if the mail is on its way already.
    pub fn unschedule(&mut self, id: MessageId, due: i64) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        let waiting: Option<Option<i64>> = step
            .query_row(
                "SELECT replaces FROM outgoing
                WHERE message = ?1 AND state = 'Waiting' AND planned > 0",
                [id.0],
                |row| row.get(0),
            )
            .optional()?;
        let Some(replaces) = waiting else {
            return Ok(false);
        };
        // The draft that it was would be a second copy of it.
        if let Some(draft) = replaces {
            drop_written(&step, draft)?;
        }
        step.execute("DELETE FROM outgoing WHERE message = ?1", [id.0])?;
        place_in_drafts(&step, id.0, due)?;
        step.commit()?;
        Ok(true)
    }

    /// Gives a mail that is about to go out the date of now.
    pub fn date_now(&self, id: MessageId, now: i64) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE message SET date = ?2 WHERE id = ?1",
            params![id.0, now],
        )?;
        Ok(())
    }
}
