//! The changes that the server does not know yet, and what becomes of them when
//! it answers.

use rusqlite::{OptionalExtension, Transaction, params};

use super::accounts::from_json;
use super::{FolderPlace, Store, StoreError};
use crate::protocol::{AccountId, Flag, FolderId, MessageId};

/// So many messages are changed on the server at once.
const BATCH: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Flag(Flag, bool),
    Move(FolderId),
    /// Delete it for good.
    Remove,
    /// Put a draft of ours into the folder.
    Append,
}

/// The same change to one or more messages of a folder, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiting {
    pub folder: FolderPlace,
    pub change: Change,
    /// The connection ended the last time, so the server may have done it.
    pub again: bool,
    pub messages: Vec<Affected>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Affected {
    pub action: i64,
    pub message: MessageId,
    /// `None` if the server has not said where it is.
    pub uid: Option<u32>,
}

impl Store {
    /// Takes the next changes for the server. They stay here until it answered.
    pub fn next_change(
        &mut self,
        account: AccountId,
        now: i64,
    ) -> Result<Option<Waiting>, StoreError> {
        let step = self.db.transaction()?;
        let all: Vec<(Affected, FolderPlace, Change, bool)> = step
            .prepare_cached(
                "SELECT a.id, a.message, f.id, f.account, f.path, f.role, a.kind, a.is_on,
                    a.target,
                    (SELECT uid FROM placement p
                    WHERE p.message = a.message AND p.folder = a.folder AND uid > 0),
                    a.doing
                FROM action a JOIN folder f ON f.id = a.folder
                WHERE f.account = ?1 AND f.path <> '' AND a.due <= ?2 ORDER BY a.id LIMIT ?3",
            )?
            .query_map(params![account.0, now, BATCH], waiting)?
            .collect::<Result<_, _>>()?;
        let mut all = all.into_iter();
        let Some((first, folder, change, again)) = all.next() else {
            return Ok(None);
        };
        let mut messages = vec![first];
        // One draft at a time, and others need a look first.
        if change != Change::Append && first.uid.is_some() && !again {
            let same = all.take_while(|(one, other, what, again)| {
                *other == folder && *what == change && !again && one.uid.is_some()
            });
            messages.extend(same.map(|(one, ..)| one));
        }
        for one in &messages {
            step.prepare_cached("UPDATE action SET doing = 1 WHERE id = ?1")?
                .execute([one.action])?;
        }
        step.commit()?;
        Ok(Some(Waiting {
            folder,
            change,
            again,
            messages,
        }))
    }

    /// When something is due that is not yet.
    pub fn next_change_at(&self, account: AccountId) -> Result<Option<i64>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT min(a.due) FROM action a JOIN folder f ON f.id = a.folder
            WHERE f.account = ?1 AND f.path <> '' AND a.due < ?2",
        )?;
        Ok(one.query_row([account.0, super::written::NEVER], |row| row.get(0))?)
    }

    /// Nobody knows how far these came when the connection ended.
    pub fn restart_changes(&self, account: AccountId) -> Result<(), StoreError> {
        self.db.execute(
            "UPDATE action SET doing = 2
            WHERE doing = 1 AND folder IN (SELECT id FROM folder WHERE account = ?1)",
            [account.0],
        )?;
        Ok(())
    }

    /// The server did it, or the message is gone there.
    pub fn change_done(&mut self, done: &Waiting) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for one in &done.messages {
            step.prepare_cached("DELETE FROM action WHERE id = ?1")?
                .execute([one.action])?;
            if matches!(done.change, Change::Move(_) | Change::Remove) {
                step.prepare_cached(
                    "DELETE FROM placement WHERE message = ?1 AND folder = ?2 AND uid = ?3",
                )?
                .execute(params![one.message.0, done.folder.id.0, one.uid])?;
            }
        }
        Ok(step.commit()?)
    }

    /// The server does not want it. Everything is as before.
    pub fn change_refused(&mut self, refused: &Waiting) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for one in &refused.messages {
            restore(&step, one.action)?;
        }
        Ok(step.commit()?)
    }

    /// Under which numbers the server has the messages of a change now. One that
    /// is gone there is left out.
    pub fn look_again(&self, waiting: &Waiting) -> Result<Vec<u32>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT uid FROM placement WHERE message = ?1 AND folder = ?2 AND uid > 0",
        )?;
        let mut uids = Vec::new();
        for affected in &waiting.messages {
            let place = [affected.message.0, waiting.folder.id.0];
            let uid: Option<u32> = one.query_row(place, |row| row.get(0)).optional()?;
            uids.extend(uid);
        }
        Ok(uids)
    }

    /// The server has no room or no wish for it now. It is tried again later.
    pub fn put_off(&self, waiting: &Waiting, until: i64) -> Result<(), StoreError> {
        for one in &waiting.messages {
            // A draft can be replaced while the server is busy with it. Nobody
            // needs the old one then.
            let dropped = self.db.execute(
                "DELETE FROM action WHERE id = ?1 AND kind = 'Append'
                    AND EXISTS (SELECT 1 FROM action a
                        WHERE a.message = action.message AND a.folder = action.folder
                            AND a.kind = 'Remove')",
                [one.action],
            )?;
            if dropped == 0 {
                self.db.execute(
                    "UPDATE action SET doing = 0, due = ?2 WHERE id = ?1",
                    [one.action, until],
                )?;
            }
        }
        Ok(())
    }

    /// Forgets places that the server did not confirm although it was asked.
    /// Only for a folder that was read a moment ago.
    pub fn drop_unconfirmed(&self, folder: FolderId) -> Result<bool, StoreError> {
        let dropped = self.db.prepare_cached(
            "DELETE FROM placement WHERE folder = ?1 AND uid < 0
                AND NOT EXISTS (SELECT 1 FROM outgoing WHERE message = placement.message)
                AND NOT EXISTS (SELECT 1 FROM action a WHERE a.message = placement.message
                    AND (a.target = ?1 OR (a.folder = ?1 AND a.kind = 'Append')))",
        )?;
        let mut dropped = dropped;
        Ok(dropped.execute([folder.0])? > 0)
    }
}

/// Shows what waits for the server again, after its own state was stored.
pub(super) fn apply_waiting(step: &Transaction<'_>, folder: FolderId) -> Result<(), StoreError> {
    let all: Vec<(i64, String, bool)> = step
        .prepare_cached("SELECT message, kind, is_on FROM action WHERE folder = ?1 ORDER BY id")?
        .query_map([folder.0], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    for (message, kind, on) in all {
        let (column, on) = match kind.as_str() {
            "Seen" => ("seen", on),
            "Flagged" => ("flagged", on),
            "Answered" => ("answered", on),
            "Move" | "Remove" => ("deleted", true),
            _ => continue,
        };
        step.prepare_cached(&format!(
            "UPDATE placement SET {column} = ?3 WHERE message = ?1 AND folder = ?2 AND uid > 0"
        ))?
        .execute(params![message, folder.0, on])?;
    }
    Ok(())
}

/// Takes a change back, as if it never happened.
pub(super) fn restore(step: &Transaction<'_>, action: i64) -> Result<(), StoreError> {
    let found: Option<(i64, i64, String, bool, Option<i64>)> = step
        .prepare_cached("SELECT message, folder, kind, is_on, target FROM action WHERE id = ?1")?
        .query_row([action], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .optional()?;
    let Some((message, folder, kind, on, target)) = found else {
        return Ok(());
    };
    step.prepare_cached("DELETE FROM action WHERE id = ?1")?
        .execute([action])?;
    let column = match kind.as_str() {
        "Seen" => "seen",
        "Flagged" => "flagged",
        "Answered" => "answered",
        "Move" | "Remove" => "deleted",
        _ => return Ok(()),
    };
    let on = column != "deleted" && !on;
    step.prepare_cached(&format!(
        "UPDATE placement SET {column} = ?3 WHERE message = ?1 AND folder = ?2"
    ))?
    .execute(params![message, folder, on])?;
    step.prepare_cached("DELETE FROM placement WHERE message = ?1 AND folder = ?2 AND uid < 0")?
        .execute(params![message, target])?;
    Ok(())
}

fn waiting(row: &rusqlite::Row<'_>) -> rusqlite::Result<(Affected, FolderPlace, Change, bool)> {
    let role = match row.get_ref(5)? {
        rusqlite::types::ValueRef::Null => None,
        _ => Some(from_json(row, 5)?),
    };
    let place = FolderPlace {
        id: FolderId(row.get(2)?),
        account: AccountId(row.get(3)?),
        path: row.get(4)?,
        role,
    };
    let kind: String = row.get(6)?;
    let change = match kind.as_str() {
        "Seen" => Change::Flag(Flag::Seen, row.get(7)?),
        "Flagged" => Change::Flag(Flag::Flagged, row.get(7)?),
        "Answered" => Change::Flag(Flag::Answered, row.get(7)?),
        "Move" => Change::Move(FolderId(row.get(8)?)),
        "Append" => Change::Append,
        "Remove" => Change::Remove,
        // Deleting is not a guess.
        _ => {
            let error = format!("unknown change {kind}").into();
            return Err(rusqlite::Error::FromSqlConversionFailure(
                6,
                rusqlite::types::Type::Text,
                error,
            ));
        }
    };
    let affected = Affected {
        action: row.get(0)?,
        message: MessageId(row.get(1)?),
        uid: row.get(9)?,
    };
    Ok((affected, place, change, row.get::<_, u8>(10)? != 0))
}
