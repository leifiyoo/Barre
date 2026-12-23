use barre_mime::{Address, Headers};
use barre_net::Flags;
use rusqlite::{OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

use super::accounts::to_json;
use super::people::{add_contacts, has_contacts};
use super::threads::thread_of;
use super::{Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId, Role};

/// Strangers choose these texts, so each has an end.
const LONGEST_SUBJECT: usize = 1_000;
pub(super) const LONGEST_NAME: usize = 200;
const LONGEST_ADDRESS: usize = 320;

/// A message in a folder, as far as its headers tell.
#[derive(Debug, Clone)]
pub struct NewMessage {
    pub uid: u32,
    pub flags: Flags,
    pub key: MessageKey,
    pub headers: Headers,
    /// When the server got it, in seconds since 1970.
    pub received: i64,
    pub size: u32,
    pub gmail_thread: Option<u64>,
}

/// The same for the same mail in every folder of an account.
pub type MessageKey = [u8; 32];

impl Store {
    /// Stores messages of a folder. What is there already is not doubled, only
    /// its flags are updated. Returns those that the account did not have yet.
    pub fn upsert_headers(
        &mut self,
        folder: FolderId,
        messages: &[NewMessage],
    ) -> Result<Vec<MessageId>, StoreError> {
        let step = self.db.transaction()?;
        let (account, sent) = about(&step, folder)?;
        let mut new = Vec::new();
        for message in messages {
            let (known, key) = find(&step, account, folder, message.uid, message.key)?;
            let id = match known {
                Some(id) => id,
                None => {
                    let id = insert(&step, account, message, &key)?;
                    new.push(MessageId(id));
                    id
                }
            };
            put(&step, folder, message.uid, id, message.flags)?;
            if sent {
                add_contacts(&step, id, &message.headers)?;
            }
        }
        step.commit()?;
        Ok(new)
    }

    /// Notes messages that the account already has in another folder. Returns
    /// the UIDs of those it does not have.
    pub fn place_known(
        &mut self,
        folder: FolderId,
        messages: &[(u32, Flags, MessageKey)],
    ) -> Result<Vec<u32>, StoreError> {
        let step = self.db.transaction()?;
        let (account, sent) = about(&step, folder)?;
        let mut unknown = Vec::new();
        for (uid, flags, key) in messages {
            match find(&step, account, folder, *uid, *key)?.0 {
                // Gmail lists sent mail in "All mail" too. Its recipients still
                // have to be read.
                Some(id) if sent && !has_contacts(&step, id)? => unknown.push(*uid),
                Some(id) => put(&step, folder, *uid, id, *flags)?,
                None => unknown.push(*uid),
            }
        }
        step.commit()?;
        Ok(unknown)
    }

    /// In ascending order.
    pub fn uids(&self, folder: FolderId) -> Result<Vec<u32>, StoreError> {
        let mut all = self
            .db
            .prepare_cached("SELECT uid FROM placement WHERE folder = ?1 ORDER BY uid")?;
        let all = all.query_map([folder.0], |row| row.get(0))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// True if any flag was different.
    pub fn set_flags(
        &mut self,
        folder: FolderId,
        flags: &[(u32, Flags)],
    ) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        let mut changed = 0;
        for (uid, flags) in flags {
            changed += step
                .prepare_cached(
                    "UPDATE placement
                    SET seen = ?3, flagged = ?4, answered = ?5, draft = ?6, deleted = ?7
                    WHERE folder = ?1 AND uid = ?2
                        AND (seen, flagged, answered, draft, deleted) <> (?3, ?4, ?5, ?6, ?7)",
                )?
                .execute(params![
                    folder.0,
                    uid,
                    flags.seen,
                    flags.flagged,
                    flags.answered,
                    flags.draft,
                    flags.deleted
                ])?;
        }
        step.commit()?;
        Ok(changed > 0)
    }

    /// Takes messages out of a folder. They stay stored until `sweep_messages`,
    /// because they may turn up in another folder a moment later.
    pub fn remove_uids(&mut self, folder: FolderId, uids: &[u32]) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        for uid in uids {
            step.prepare_cached("DELETE FROM placement WHERE folder = ?1 AND uid = ?2")?
                .execute(params![folder.0, uid])?;
        }
        Ok(step.commit()?)
    }

    /// Forgets what is in a folder, because its UIDs mean other messages now.
    pub fn clear_folder(&self, folder: FolderId) -> Result<(), StoreError> {
        self.db
            .execute("DELETE FROM placement WHERE folder = ?1", [folder.0])?;
        Ok(())
    }

    pub fn has_message(&self, id: MessageId) -> Result<bool, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT 1 FROM message WHERE id = ?1")?;
        Ok(one.exists([id.0])?)
    }

    /// Deletes messages that were in no folder the last time either. Once is not
    /// enough: a message can move into a folder that was read a moment before.
    pub fn sweep_messages(&mut self, account: AccountId) -> Result<Vec<MessageId>, StoreError> {
        const NOWHERE: &str = "NOT EXISTS (SELECT 1 FROM placement WHERE message = message.id)";
        let step = self.db.transaction()?;
        let gone: Vec<_> = step
            .prepare(&format!(
                "DELETE FROM message WHERE account = ?1 AND lost = 1 AND {NOWHERE} RETURNING id"
            ))?
            .query_map([account.0], |row| Ok(MessageId(row.get(0)?)))?
            .collect::<Result<_, _>>()?;
        step.execute(
            &format!(
                "UPDATE message SET lost = {NOWHERE} WHERE account = ?1 AND lost <> {NOWHERE}"
            ),
            [account.0],
        )?;
        if !gone.is_empty() {
            step.execute(
                "DELETE FROM mention WHERE account = ?1
                    AND NOT EXISTS (SELECT 1 FROM message WHERE thread = mention.thread)",
                [account.0],
            )?;
        }
        step.commit()?;
        Ok(gone)
    }
}

/// The account of a folder, and whether it holds sent mail.
fn about(step: &Transaction<'_>, folder: FolderId) -> Result<(i64, bool), StoreError> {
    let sent = to_json(&Role::Sent)?;
    let mut one = step.prepare_cached("SELECT account, role IS ?2 FROM folder WHERE id = ?1")?;
    Ok(one.query_row(params![folder.0, sent], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?)
}

/// The message with this key, and the key to store it with if there is none.
///
/// Senders choose what the key is made of. Somebody who got the same mail could
/// send a copy with another text, and it would hide the real one. So two in one
/// folder are two messages, whatever their key says.
fn find(
    step: &Transaction<'_>,
    account: i64,
    folder: FolderId,
    uid: u32,
    key: MessageKey,
) -> Result<(Option<i64>, MessageKey), StoreError> {
    let Some(id) = by_key(step, account, &key)? else {
        return Ok((None, key));
    };
    let mut twin = step.prepare_cached(
        "SELECT 1 FROM placement WHERE message = ?1 AND folder = ?2 AND uid <> ?3",
    )?;
    if !twin.exists(params![id, folder.0, uid])? {
        return Ok((Some(id), key));
    }
    let own = Sha256::new()
        .chain_update(key)
        .chain_update(folder.0.to_le_bytes())
        .chain_update(uid.to_le_bytes())
        .finalize()
        .into();
    Ok((by_key(step, account, &own)?, own))
}

fn by_key(
    step: &Transaction<'_>,
    account: i64,
    key: &MessageKey,
) -> Result<Option<i64>, StoreError> {
    let mut one = step.prepare_cached("SELECT id FROM message WHERE account = ?1 AND key = ?2")?;
    Ok(one
        .query_row(params![account, key], |row| row.get(0))
        .optional()?)
}

fn insert(
    step: &Transaction<'_>,
    account: i64,
    new: &NewMessage,
    key: &MessageKey,
) -> Result<i64, StoreError> {
    let headers = &new.headers;
    let (name, address, subject) = line_of(headers);
    step.prepare_cached(
        "INSERT INTO message(
            account, key, thread, message_id, from_name, from_address, subject, date, size
        ) VALUES (?1, ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?
    .execute(params![
        account,
        key,
        headers.message_id,
        name,
        address,
        subject,
        date_of(headers.date, new.received),
        new.size
    ])?;
    let id = step.last_insert_rowid();
    let thread = thread_of(step, account, id, headers, new.gmail_thread)?;
    step.prepare_cached("UPDATE message SET thread = ?2 WHERE id = ?1")?
        .execute([id, thread])?;
    step.prepare_cached(
        "INSERT INTO message_search(rowid, sender, subject, text) VALUES (?1, ?2, ?3, '')",
    )?
    .execute(params![id, format!("{name} {address}"), subject])?;
    Ok(id)
}

/// What the list shows: name, address and subject.
pub(super) fn line_of(headers: &Headers) -> (String, String, String) {
    let from = headers.from.first();
    (
        start(from.map_or("", Address::label), LONGEST_NAME),
        from.map_or(String::new(), |from| address_key(&from.email)),
        start(&headers.subject, LONGEST_SUBJECT),
    )
}

fn put(
    step: &Transaction<'_>,
    folder: FolderId,
    uid: u32,
    message: i64,
    flags: Flags,
) -> Result<(), StoreError> {
    step.prepare_cached(
        "INSERT OR REPLACE INTO placement(
            folder, uid, message, date, seen, flagged, answered, draft, deleted
        ) SELECT ?1, ?2, id, date, ?4, ?5, ?6, ?7, ?8 FROM message WHERE id = ?3",
    )?
    .execute(params![
        folder.0,
        uid,
        message,
        flags.seen,
        flags.flagged,
        flags.answered,
        flags.draft,
        flags.deleted
    ])?;
    Ok(())
}

/// Two ways to write one address compare as equal.
pub(super) fn address_key(address: &str) -> String {
    start(address.trim(), LONGEST_ADDRESS).to_lowercase()
}

pub(super) fn start(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

/// The sender chooses the date in the mail, so a mail could sit on top of the
/// list for years. The time of arrival counts then. It is wrong only for mail
/// that was copied from another provider, and there the date is much older.
fn date_of(written: Option<i64>, received: i64) -> i64 {
    const WEEK: i64 = 7 * 24 * 60 * 60;
    match written {
        Some(written) if received <= 0 || written < received - WEEK => written,
        _ => received,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_from_the_future_does_not_stay_on_top() {
        let now = 1_800_000_000;
        assert_eq!(date_of(Some(now + 90_000), now), now);
        assert_eq!(date_of(Some(now - 60), now), now);
        assert_eq!(date_of(None, now), now);
        // Copied from another provider.
        assert_eq!(date_of(Some(now - 90_000_000), now), now - 90_000_000);
        // A server without dates.
        assert_eq!(date_of(Some(now), 0), now);
    }
}
