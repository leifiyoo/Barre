//! The outbox. A mail in it is in one of these states:
//!
//! - `Waiting`: it is sent when it is due.
//! - `Sending`: the server is getting it right now.
//! - `Unsure`: the connection or Barre ended before the server answered, see
//!   `unsure.rs`.
//! - `Failed`: only the user can send it again.
//!
//! A mail that was sent is a normal message in the sent folder.

use barre_mime::Headers;
use rusqlite::{OptionalExtension, Transaction, params};

use super::accounts::from_json;
use super::actions::{flag, place_before};
use super::followup::start_waiting;
use super::people::add_contacts;
use super::written::{People, drop_written, folder_of, upload};
use super::{Store, StoreError};
use crate::protocol::{AccountId, Flag, MessageId, Role};

/// What the server has to know besides the mail itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub from: String,
    pub people: People,
    /// How often the server put it off.
    pub tries: u32,
    /// How often the server could not be reached since then.
    pub offline: u32,
    /// The user chose the time to send it.
    pub planned: bool,
}

/// Why a mail has to wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delay {
    /// The server does not take it now.
    Server,
    /// There is no way to the server.
    Network,
}

/// Who puts a mail into the sent folder of the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Copy {
    /// Barre does.
    Ours,
    /// The server does when it sends the mail.
    Theirs,
}

/// The optional parts of queuing mail, committed with the envelope.
#[derive(Default)]
pub(crate) struct SendOptions {
    pub planned: bool,
    pub remind: Option<u16>,
}

impl Store {
    /// Hands a written mail to the outbox.
    pub fn queue(
        &mut self,
        id: MessageId,
        from: &str,
        due: i64,
        replaces: Option<MessageId>,
        answers: Option<&str>,
    ) -> Result<(), StoreError> {
        self.queue_with(id, from, due, replaces, answers, SendOptions::default())
    }

    pub(crate) fn queue_with(
        &mut self,
        id: MessageId,
        from: &str,
        due: i64,
        replaces: Option<MessageId>,
        answers: Option<&str>,
        options: SendOptions,
    ) -> Result<(), StoreError> {
        // If any write fails, the composer reports that the mail was not
        // queued. The outbox must never pick it up after that.
        let step = self.db.transaction()?;
        step.execute(
            "INSERT INTO outgoing(message, state, sender, due, replaces, answers, planned)
            SELECT ?1, 'Waiting', ?2, ?3, (SELECT id FROM message WHERE id = ?4),
                (SELECT max(m.id) FROM message m WHERE m.message_id = ?5
                    AND m.account = (SELECT account FROM message WHERE id = ?1)), ?6",
            params![
                id.0,
                from,
                due,
                replaces.map(|id| id.0),
                answers,
                if options.planned { due } else { 0 }
            ],
        )?;
        if let Some(days) = options.remind {
            step.execute(
                "INSERT INTO followup(message, days) VALUES (?1, ?2)",
                params![id.0, days],
            )?;
        }
        Ok(step.commit()?)
    }

    /// The next mail of an account, and when it is due.
    pub fn next_outgoing(
        &self,
        account: AccountId,
    ) -> Result<Option<(MessageId, i64)>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT o.message, o.due FROM outgoing o JOIN message m ON m.id = o.message
            WHERE m.account = ?1 AND o.state = 'Waiting' ORDER BY o.due, o.message LIMIT 1",
        )?;
        let next = one.query_row([account.0], |row| Ok((MessageId(row.get(0)?), row.get(1)?)));
        Ok(next.optional()?)
    }

    /// From here on undo is over. `None` if it was taken back a moment before.
    pub fn begin_sending(&self, id: MessageId) -> Result<Option<Envelope>, StoreError> {
        let begun = self.db.execute(
            "UPDATE outgoing SET state = 'Sending', started = 0
            WHERE message = ?1 AND state = 'Waiting'",
            [id.0],
        )?;
        if begun == 0 {
            return Ok(None);
        }
        let mut one = self.db.prepare_cached(
            "SELECT o.sender, w.people, o.tries, o.offline, o.planned FROM outgoing o
            JOIN written w ON w.message = o.message WHERE o.message = ?1",
        )?;
        let envelope = one.query_row([id.0], |row| {
            Ok(Envelope {
                from: row.get(0)?,
                people: from_json(row, 1)?,
                tries: row.get(2)?,
                offline: row.get(3)?,
                planned: row.get::<_, i64>(4)? > 0,
            })
        });
        Ok(envelope.optional()?)
    }

    /// It was not sent, and is tried again.
    pub fn send_later(&self, id: MessageId, due: i64, why: Delay) -> Result<(), StoreError> {
        let count = match why {
            Delay::Server => "tries = tries + 1, offline = 0",
            Delay::Network => "offline = offline + 1",
        };
        self.db.execute(
            &format!("UPDATE outgoing SET state = 'Waiting', due = ?2, {count} WHERE message = ?1"),
            [id.0, due],
        )?;
        Ok(())
    }

    /// The server can be reached again, so nothing waits for that any longer.
    pub fn network_back(&self, account: AccountId) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET due = 0, offline = 0 WHERE state = 'Waiting' AND offline > 0
                AND message IN (SELECT id FROM message WHERE account = ?1)",
            [account.0],
        )?;
        Ok(())
    }

    /// It was not sent, and trying again would not help.
    pub fn send_failed(&self, id: MessageId, reason: &str) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE outgoing SET state = 'Failed', started = 0, reason = ?2 WHERE message = ?1",
            params![id.0, reason],
        )?;
        Ok(())
    }

    /// Undo. False if the mail is on its way already.
    pub fn take_back(&self, id: MessageId) -> Result<bool, StoreError> {
        let taken = self.db.execute(
            "DELETE FROM message WHERE id =
                (SELECT message FROM outgoing WHERE message = ?1 AND state = 'Waiting')",
            [id.0],
        )?;
        Ok(taken > 0)
    }

    /// The mails that were not sent, with the reasons.
    pub fn failures(&self) -> Result<Vec<(MessageId, String)>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT message, reason FROM outgoing WHERE state = 'Failed' ORDER BY message",
        )?;
        let all = all.query_map([], |row| Ok((MessageId(row.get(0)?), row.get(1)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// The server has it. The mail moves to the sent folder, and the draft that
    /// it was goes. False if the account has no folder for a copy.
    pub fn sent(&mut self, id: MessageId, copy: Copy) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        finish(&step, id.0)?;
        let folder = folder_of(&step, id.0, Role::Sent)?;
        if let Some(folder) = folder {
            place_before(&step, id.0, folder, None)?;
            if copy == Copy::Ours {
                upload(&step, id.0, folder, 0)?;
            }
        }
        step.commit()?;
        Ok(folder.is_some())
    }

    /// Throws away mails that are not sent yet. They go to the trash if there is
    /// one. Returns the other messages.
    pub fn trash_outgoing(&mut self, ids: &[MessageId]) -> Result<Vec<MessageId>, StoreError> {
        let step = self.db.transaction()?;
        let mut others = Vec::new();
        for id in ids {
            // The draft of a mail that waited for its time goes with it.
            let draft: Option<Option<i64>> = step
                .query_row(
                    "SELECT replaces FROM outgoing
                    WHERE message = ?1 AND state <> 'Sending' AND planned > 0",
                    [id.0],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(draft) = draft.flatten() {
                drop_written(&step, draft)?;
            }
            let gone = step.execute(
                "DELETE FROM outgoing WHERE message = ?1 AND state <> 'Sending'",
                [id.0],
            )?;
            if gone == 0 {
                others.push(*id);
            } else if let Some(folder) = folder_of(&step, id.0, Role::Trash)? {
                place_before(&step, id.0, folder, None)?;
                upload(&step, id.0, folder, 0)?;
            }
        }
        step.commit()?;
        Ok(others)
    }
}

/// What else changes once a mail was sent.
pub(super) fn finish(step: &Transaction<'_>, message: i64) -> Result<(), StoreError> {
    start_waiting(step, message)?;
    let known: Option<(Option<i64>, Option<i64>, People)> = step
        .prepare_cached(
            "SELECT o.replaces, o.answers, w.people FROM outgoing o
            JOIN written w ON w.message = o.message WHERE o.message = ?1",
        )?
        .query_row([message], |row| {
            Ok((row.get(0)?, row.get(1)?, from_json(row, 2)?))
        })
        .optional()?;
    let Some((replaces, answers, people)) = known else {
        return Ok(());
    };
    if let Some(draft) = replaces {
        drop_written(step, draft)?;
    }
    if let Some(answered) = answers {
        flag(step, MessageId(answered), Flag::Answered, true)?;
    }
    let headers = Headers {
        to: people.to,
        cc: people.cc,
        bcc: people.bcc,
        ..Headers::default()
    };
    add_contacts(step, message, &headers)?;
    step.execute("DELETE FROM outgoing WHERE message = ?1", [message])?;
    Ok(())
}
