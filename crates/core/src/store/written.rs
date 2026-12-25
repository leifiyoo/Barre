//! Mails that Barre wrote itself: drafts, and what is on its way out.

use barre_mime::{Address, Headers};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::accounts::to_json;
use super::actions::{place_before, remove};
use super::messages::{NewMessage, insert};
use super::{Store, StoreError};
use crate::protocol::{AccountId, MessageId, Role};

/// The recipients as they were typed. The mail itself has no blind copies, and
/// a draft can have addresses that are not finished.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct People {
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub bcc: Vec<Address>,
}

/// A change that only this computer knows.
pub(super) const NEVER: i64 = i64::MAX;

impl Store {
    /// Adds a mail of the user. It is in no folder yet.
    pub fn add_written(
        &mut self,
        account: AccountId,
        headers: &Headers,
        size: usize,
        people: &People,
        now: i64,
    ) -> Result<MessageId, StoreError> {
        let id = headers.message_id.clone().unwrap_or_default();
        let new = NewMessage {
            uid: 0,
            flags: barre_net::Flags::default(),
            key: Sha256::new()
                .chain_update(b"written")
                .chain_update(id)
                .finalize()
                .into(),
            content: None,
            headers: headers.clone(),
            received: now,
            size: u32::try_from(size).unwrap_or(u32::MAX),
            gmail_thread: None,
        };
        let step = self.db.transaction()?;
        let id = insert(&step, account.0, &new, &new.key)?;
        step.execute(
            "INSERT INTO written(message, people) VALUES (?1, ?2)",
            params![id, to_json(people)?],
        )?;
        step.commit()?;
        Ok(MessageId(id))
    }

    /// `None` for a mail that Barre did not write.
    pub fn people(&self, id: MessageId) -> Result<Option<People>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT people FROM written WHERE message = ?1")?;
        let people = one.query_row([id.0], |row| super::accounts::from_json(row, 0));
        Ok(people.optional()?)
    }

    /// Puts a written mail into the drafts. The server gets it when it is `due`,
    /// or never.
    pub fn place_draft(&mut self, id: MessageId, due: Option<i64>) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        place_in_drafts(&step, id.0, due.unwrap_or(NEVER))?;
        Ok(step.commit()?)
    }

    /// Deletes a draft, or a mail that could not be sent, because another one
    /// takes its place.
    pub fn drop_written(&mut self, id: MessageId) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        drop_written(&step, id.0)?;
        Ok(step.commit()?)
    }
}

pub(super) fn place_in_drafts(
    step: &Transaction<'_>,
    message: i64,
    due: i64,
) -> Result<(), StoreError> {
    let folder = drafts_folder(step, message)?;
    place_before(step, message, folder, None)?;
    step.execute(
        "UPDATE placement SET draft = 1 WHERE message = ?1 AND folder = ?2",
        [message, folder],
    )?;
    upload(step, message, folder, due)
}

/// Lets the sync store the file of a message in this folder.
pub(super) fn upload(
    step: &Transaction<'_>,
    message: i64,
    folder: i64,
    due: i64,
) -> Result<(), StoreError> {
    step.execute(
        "INSERT INTO action(message, folder, kind, due) VALUES (?1, ?2, 'Append', ?3)",
        [message, folder, due],
    )?;
    Ok(())
}

pub(super) fn drop_written(step: &Transaction<'_>, message: i64) -> Result<(), StoreError> {
    let folders: Vec<i64> = step
        .prepare_cached(
            "SELECT p.folder FROM placement p JOIN folder f ON f.id = p.folder
            WHERE p.message = ?1 AND f.role = ?2",
        )?
        .query_map(params![message, to_json(&Role::Drafts)?], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for folder in folders {
        remove(step, message, folder)?;
    }
    step.execute("DELETE FROM outgoing WHERE message = ?1", [message])?;
    Ok(())
}

/// The folder of the account for this, if it has one.
pub(super) fn folder_of(
    step: &Transaction<'_>,
    message: i64,
    role: Role,
) -> Result<Option<i64>, StoreError> {
    let mut one = step.prepare_cached(
        "SELECT f.id FROM folder f JOIN message m ON m.account = f.account
        WHERE m.id = ?1 AND f.role = ?2 ORDER BY f.path = '', f.position LIMIT 1",
    )?;
    let folder = one.query_row(params![message, to_json(&role)?], |row| row.get(0));
    Ok(folder.optional()?)
}

/// A new account has no folders yet, and some servers have none for drafts. What
/// the user wrote stays on this computer then, in a folder without a path.
pub(super) fn drafts_folder(step: &Transaction<'_>, message: i64) -> Result<i64, StoreError> {
    if let Some(folder) = folder_of(step, message, Role::Drafts)? {
        return Ok(folder);
    }
    step.execute(
        "INSERT INTO folder(account, path, name, role, position)
        SELECT account, '', 'Drafts', ?2, 0 FROM message WHERE id = ?1",
        params![message, to_json(&Role::Drafts)?],
    )?;
    Ok(step.last_insert_rowid())
}

/// The server has a folder for drafts now, so those from this computer go there.
pub(super) fn settle_drafts(step: &Transaction<'_>, account: AccountId) -> Result<(), StoreError> {
    let drafts = to_json(&Role::Drafts)?;
    let find = |here: &str| -> Result<Option<i64>, StoreError> {
        let mut one = step.prepare_cached(&format!(
            "SELECT id FROM folder WHERE account = ?1 AND role = ?2 AND path {here} ''"
        ))?;
        let folder = one.query_row(params![account.0, drafts], |row| row.get(0));
        Ok(folder.optional()?)
    };
    let (Some(from), Some(to)) = (find("=")?, find("<>")?) else {
        return Ok(());
    };
    step.execute(
        "UPDATE placement SET folder = ?2, uid = uid +
            (SELECT min(0, coalesce(min(uid), 0)) FROM placement WHERE folder = ?2)
        WHERE folder = ?1",
        [from, to],
    )?;
    step.execute(
        "UPDATE action SET folder = ?2 WHERE folder = ?1",
        [from, to],
    )?;
    step.execute("DELETE FROM folder WHERE id = ?1", [from])?;
    Ok(())
}
