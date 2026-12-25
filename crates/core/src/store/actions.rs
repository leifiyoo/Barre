//! What the user did to stored messages and the server does not know yet.
//!
//! Each change shows at once. A placement with a negative UID is one that the
//! server has not confirmed. One that the message leaves counts as deleted
//! until the server did it.

use rusqlite::{OptionalExtension, Transaction, params};

use super::accounts::to_json;
use super::waiting::restore;
use super::written::NEVER;
use super::{Store, StoreError};
use crate::protocol::{Flag, FolderId, MessageId, Role};

/// A message that went from one folder to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    pub message: MessageId,
    pub from: FolderId,
    pub to: FolderId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Folder(FolderId),
    /// The folder of the account that is used for this.
    Role(Role),
}

/// What became of the messages that should move.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Moves {
    pub moved: Vec<Moved>,
    /// Some belong to an account without such a folder.
    pub without_folder: bool,
}

impl Store {
    /// Sets a flag wherever the messages are.
    pub fn flag(&mut self, ids: &[MessageId], which: Flag, on: bool) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for id in ids {
            flag(&step, *id, which, on)?;
        }
        Ok(step.commit()?)
    }

    /// Marks what is unread in these folders as read.
    pub fn read_all(&mut self, folders: &[FolderId]) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for folder in folders {
            let unread: Vec<i64> = step
                .prepare_cached(
                    "SELECT message FROM placement WHERE folder = ?1 AND seen = 0 AND deleted = 0",
                )?
                .query_map([folder.0], |row| row.get(0))?
                .collect::<Result<_, _>>()?;
            for message in unread {
                flag(&step, MessageId(message), Flag::Seen, true)?;
            }
        }
        Ok(step.commit()?)
    }

    /// Moves messages out of the folder that the user sees them in: `shown`, or
    /// the inbox.
    pub fn shift(
        &mut self,
        ids: &[MessageId],
        shown: Option<FolderId>,
        target: Target,
    ) -> Result<Moves, StoreError> {
        let step = self.db.transaction()?;
        let mut moves = Moves::default();
        for id in ids {
            let Some((from, account)) = shown_in(&step, *id, shown)? else {
                continue;
            };
            let Some(to) = folder_for(&step, account, target)? else {
                moves.without_folder = true;
                continue;
            };
            if from != to {
                let moved = Moved {
                    message: *id,
                    from,
                    to,
                };
                shift(&step, moved)?;
                moves.moved.push(moved);
            }
        }
        step.commit()?;
        Ok(moves)
    }

    /// Takes a move back, or moves back what the server moved already.
    pub fn shift_back(&mut self, moved: &[Moved]) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for one in moved {
            let waiting: Option<i64> = step
                .prepare_cached(
                    "SELECT id FROM action WHERE message = ?1 AND folder = ?2 AND target = ?3
                        AND doing = 0 ORDER BY id DESC LIMIT 1",
                )?
                .query_row(params![one.message.0, one.from.0, one.to.0], |row| {
                    row.get(0)
                })
                .optional()?;
            match waiting {
                Some(action) => restore(&step, action)?,
                None => shift(
                    &step,
                    Moved {
                        message: one.message,
                        from: one.to,
                        to: one.from,
                    },
                )?,
            }
        }
        Ok(step.commit()?)
    }

    /// Deletes messages for good, out of one folder.
    pub fn remove_messages(
        &mut self,
        ids: &[MessageId],
        folder: FolderId,
    ) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for id in ids {
            remove(&step, id.0, folder.0)?;
        }
        Ok(step.commit()?)
    }

    /// Deletes all mail in a trash or spam folder for good. Nothing happens to
    /// any other folder.
    pub fn empty_trash(&mut self, folder: FolderId) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        let trash = to_json(&Role::Trash)?;
        let spam = to_json(&Role::Spam)?;
        let all: Vec<i64> = step
            .prepare_cached(
                "SELECT p.message FROM placement p JOIN folder f ON f.id = p.folder
                WHERE f.id = ?1 AND f.role IN (?2, ?3) AND p.deleted = 0",
            )?
            .query_map(params![folder.0, trash, spam], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for message in all {
            remove(&step, message, folder.0)?;
        }
        Ok(step.commit()?)
    }

    /// Which of the messages the user sees in the trash. What is in another
    /// folder as well counts only when it is `shown` there.
    pub fn in_trash(
        &mut self,
        ids: &[MessageId],
        shown: Option<FolderId>,
    ) -> Result<Vec<(MessageId, FolderId)>, StoreError> {
        let step = self.db.transaction()?;
        let trash = to_json(&Role::Trash)?;
        let mut found = Vec::new();
        for id in ids {
            let Some((folder, _)) = shown_in(&step, *id, shown)? else {
                continue;
            };
            let is_trash = step
                .prepare_cached("SELECT 1 FROM folder WHERE id = ?1 AND role = ?2")?
                .exists(params![folder.0, trash])?;
            found.extend(is_trash.then_some((*id, folder)));
        }
        Ok(found)
    }
}

pub(super) fn flag(
    step: &Transaction<'_>,
    id: MessageId,
    flag: Flag,
    on: bool,
) -> Result<(), StoreError> {
    let (kind, column) = names(flag);
    let places: Vec<i64> = step
        .prepare_cached(&format!(
            "SELECT folder FROM placement WHERE message = ?1 AND {column} <> ?2"
        ))?
        .query_map(params![id.0, on], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    step.prepare_cached(&format!(
        "UPDATE placement SET {column} = ?2 WHERE message = ?1"
    ))?
    .execute(params![id.0, on])?;
    for folder in places {
        // There and back is nothing.
        let taken_back = step
            .prepare_cached(
                "DELETE FROM action
                WHERE message = ?1 AND folder = ?2 AND kind = ?3 AND doing = 0",
            )?
            .execute(params![id.0, folder, kind])?;
        if taken_back == 0 {
            step.prepare_cached(
                "INSERT INTO action(message, folder, kind, is_on) VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![id.0, folder, kind, on])?;
        }
    }
    Ok(())
}

/// Puts a message into a folder before the server did.
pub(super) fn place_before(
    step: &Transaction<'_>,
    message: i64,
    folder: i64,
    like: Option<i64>,
) -> Result<(), StoreError> {
    step.prepare_cached(
        "INSERT INTO placement(folder, uid, message, date, seen, flagged, answered, draft, deleted)
        SELECT ?2, min(0, (SELECT coalesce(min(uid), 0) FROM placement WHERE folder = ?2)) - 1,
            m.id, m.date, coalesce(p.seen, 1), coalesce(p.flagged, 0), coalesce(p.answered, 0),
            coalesce(p.draft, 0), 0
        FROM message m LEFT JOIN placement p ON p.message = m.id AND p.folder = ?3
        WHERE m.id = ?1
            AND NOT EXISTS (SELECT 1 FROM placement
                WHERE message = ?1 AND folder = ?2 AND deleted = 0)
        LIMIT 1",
    )?
    .execute(params![message, folder, like])?;
    Ok(())
}

/// Takes a message out of a folder for good. If only this computer has it there,
/// nobody else has to know.
pub(super) fn remove(step: &Transaction<'_>, message: i64, folder: i64) -> Result<(), StoreError> {
    let not_uploaded = "SELECT 1 FROM action
        WHERE message = ?1 AND folder = ?2 AND kind = 'Append' AND doing = 0
            AND NOT EXISTS (SELECT 1 FROM placement
                WHERE message = ?1 AND folder = ?2 AND uid > 0)";
    let only_here = step
        .prepare_cached(not_uploaded)?
        .exists([message, folder])?;
    // The server may have a mail whose upload was cut off. It is looked for before
    // it is removed.
    step.prepare_cached(
        "DELETE FROM action WHERE message = ?1 AND folder = ?2
            AND (doing = 0 OR (doing = 2 AND kind = 'Append'))",
    )?
    .execute([message, folder])?;
    if only_here {
        step.prepare_cached("DELETE FROM placement WHERE message = ?1 AND folder = ?2")?
            .execute([message, folder])?;
        return Ok(());
    }
    step.prepare_cached("UPDATE placement SET deleted = 1 WHERE message = ?1 AND folder = ?2")?
        .execute([message, folder])?;
    step.prepare_cached("INSERT INTO action(message, folder, kind) VALUES (?1, ?2, 'Remove')")?
        .execute([message, folder])?;
    Ok(())
}

fn shift(step: &Transaction<'_>, moved: Moved) -> Result<(), StoreError> {
    let (message, from, to) = (moved.message.0, moved.from.0, moved.to.0);
    super::snooze::forget(step, message)?;
    place_before(step, message, to, Some(from))?;
    // No server may get this one, so it moves only here.
    let kept_here = step
        .prepare_cached(
            "UPDATE action SET folder = ?3
            WHERE message = ?1 AND folder = ?2 AND kind = 'Append' AND due = ?4",
        )?
        .execute([message, from, to, NEVER])?;
    if kept_here > 0 {
        step.prepare_cached("DELETE FROM placement WHERE message = ?1 AND folder = ?2")?
            .execute([message, from])?;
        return Ok(());
    }
    step.prepare_cached("UPDATE placement SET deleted = 1 WHERE message = ?1 AND folder = ?2")?
        .execute([message, from])?;
    // A draft has to be there before it can move.
    step.prepare_cached("UPDATE action SET due = 0 WHERE message = ?1")?
        .execute([message])?;
    step.prepare_cached(
        "INSERT INTO action(message, folder, kind, target) VALUES (?1, ?2, 'Move', ?3)",
    )?
    .execute([message, from, to])?;
    Ok(())
}

/// The folder that the user means, and its account.
fn shown_in(
    step: &Transaction<'_>,
    id: MessageId,
    shown: Option<FolderId>,
) -> Result<Option<(FolderId, i64)>, StoreError> {
    let mut one = step.prepare_cached(
        "SELECT f.id, f.account FROM placement p JOIN folder f ON f.id = p.folder
        WHERE p.message = ?1 AND p.deleted = 0
        ORDER BY f.id IS NOT ?2, f.role IS NOT '\"Inbox\"',
            f.role IS '\"All\"' OR f.role IS '\"Flagged\"', f.id LIMIT 1",
    )?;
    let place = one.query_row(params![id.0, shown.map(|folder| folder.0)], |row| {
        Ok((FolderId(row.get(0)?), row.get(1)?))
    });
    Ok(place.optional()?)
}

fn folder_for(
    step: &Transaction<'_>,
    account: i64,
    target: Target,
) -> Result<Option<FolderId>, StoreError> {
    let found = match target {
        Target::Folder(id) => step
            .prepare_cached("SELECT id FROM folder WHERE account = ?1 AND id = ?2")?
            .query_row([account, id.0], |row| row.get(0)),
        // Gmail has no archive. A mail without a label is only in "All mail".
        Target::Role(role) => step
            .prepare_cached(
                "SELECT id FROM folder
                WHERE account = ?1 AND (role = ?2 OR (?2 = '\"Archive\"' AND role = '\"All\"'))
                ORDER BY role <> ?2 LIMIT 1",
            )?
            .query_row(params![account, to_json(&role)?], |row| row.get(0)),
    };
    Ok(found.optional()?.map(FolderId))
}

/// What an action and the column of a flag are called.
fn names(flag: Flag) -> (&'static str, &'static str) {
    match flag {
        Flag::Seen => ("Seen", "seen"),
        Flag::Flagged => ("Flagged", "flagged"),
        Flag::Answered => ("Answered", "answered"),
    }
}
