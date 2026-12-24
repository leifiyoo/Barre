//! Mails that may have been sent: the connection or Barre ended after the server
//! was asked to take the text, and before it answered.
//!
//! A second copy cannot be taken back, so Barre never sends such a mail by
//! itself. It looks for it in the sent folder, at first and after each sync: the
//! copy can show up late.

use rusqlite::{Transaction, params};

use super::accounts::to_json;
use super::outgoing::finish;
use super::{Store, StoreError};
use crate::protocol::{AccountId, MessageId, Role};

/// The mails that this is about.
const OPEN: &str = "(state = 'Unsure' OR (state = 'Failed' AND started = 1))";

impl Store {
    /// The server is about to get the text. From here on nobody knows whether it
    /// has the mail until it answers.
    pub fn send_started(&self, id: MessageId) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET started = 1 WHERE message = ?1 AND state = 'Sending'",
            [id.0],
        )?;
        Ok(())
    }

    pub fn send_unsure(&self, id: MessageId) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET state = 'Unsure', started = 1 WHERE message = ?1",
            [id.0],
        )?;
        Ok(())
    }

    /// Once when Barre starts. What the server had no text of is sent now.
    pub fn interrupt_sending(&self) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET state = iif(started = 1, 'Unsure', 'Waiting')
            WHERE state = 'Sending'",
            [],
        )?;
        Ok(())
    }

    pub fn unsure(&self, account: AccountId) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(&format!(
            "SELECT o.message FROM outgoing o JOIN message m ON m.id = o.message
            WHERE m.account = ?1 AND {OPEN}"
        ))?;
        let all = all.query_map([account.0], |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Looks for a mail in the sent folder, after that was read. If it is not
    /// there, the user has to decide.
    pub fn settle(&mut self, id: MessageId, reason: &str) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        let there = settle_if_sent(&step, id.0)?;
        if !there {
            step.execute(
                "UPDATE outgoing SET state = 'Failed', reason = ?2
                WHERE message = ?1 AND state = 'Unsure'",
                params![id.0, reason],
            )?;
        }
        step.commit()?;
        Ok(there)
    }

    /// The user wants to send a mail again. If it was sent after all, it only
    /// leaves the outbox. False if there is nothing to do.
    pub fn send_again(&mut self, id: MessageId, due: i64) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        let again = settle_if_sent(&step, id.0)?
            || step.execute(
                "UPDATE outgoing SET state = 'Waiting', due = ?2, tries = 0, offline = 0,
                    started = 0, reason = ''
                WHERE message = ?1 AND state = 'Failed'",
                [id.0, due],
            )? > 0;
        step.commit()?;
        Ok(again)
    }
}

/// True if the sent folder of the server has the mail. The copy there stays, and
/// ours goes.
fn settle_if_sent(step: &Transaction<'_>, id: i64) -> Result<bool, StoreError> {
    let there = step
        .prepare_cached(&format!(
            "SELECT 1 FROM outgoing o JOIN message own ON own.id = o.message
            JOIN message other ON other.account = own.account
                AND other.message_id = own.message_id
            JOIN placement p ON p.message = other.id
            JOIN folder f ON f.id = p.folder
            WHERE o.message = ?1 AND {OPEN} AND f.role = ?2 AND p.uid > 0"
        ))?
        .exists(params![id, to_json(&Role::Sent)?])?;
    if there {
        finish(step, id)?;
        step.execute("DELETE FROM message WHERE id = ?1", [id])?;
    }
    Ok(there)
}
