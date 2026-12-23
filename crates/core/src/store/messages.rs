use barre_mime::{Address, Headers};
use barre_net::Flags;
use rusqlite::{OptionalExtension, Transaction, params};
use unicode_normalization::UnicodeNormalization;

use super::accounts::to_json;
use super::threads::thread_of;
use super::{Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId, Role};

/// Strangers choose these texts, so each has an end.
const LONGEST_SUBJECT: usize = 1_000;
const LONGEST_NAME: usize = 200;
const LONGEST_ADDRESS: usize = 320;
const MOST_RECIPIENTS: usize = 200;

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
            let id = match find(&step, account, &message.key)? {
                Some(id) => id,
                None => {
                    let id = insert(&step, account, message)?;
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
            match find(&step, account, key)? {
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

    pub(super) fn has_message(&self, id: MessageId) -> Result<bool, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT 1 FROM message WHERE id = ?1")?;
        Ok(one.exists([id.0])?)
    }

    /// Deletes messages that are in no folder any more.
    pub fn sweep_messages(&mut self, account: AccountId) -> Result<usize, StoreError> {
        let step = self.db.transaction()?;
        let gone = step.execute(
            "DELETE FROM message WHERE account = ?1
                AND NOT EXISTS (SELECT 1 FROM placement WHERE message = message.id)",
            [account.0],
        )?;
        if gone > 0 {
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

fn has_contacts(step: &Transaction<'_>, id: i64) -> Result<bool, StoreError> {
    let mut one = step.prepare_cached("SELECT 1 FROM contact WHERE message = ?1")?;
    Ok(one.exists([id])?)
}

fn find(step: &Transaction<'_>, account: i64, key: &MessageKey) -> Result<Option<i64>, StoreError> {
    let mut one = step.prepare_cached("SELECT id FROM message WHERE account = ?1 AND key = ?2")?;
    Ok(one
        .query_row(params![account, key], |row| row.get(0))
        .optional()?)
}

fn insert(step: &Transaction<'_>, account: i64, new: &NewMessage) -> Result<i64, StoreError> {
    let headers = &new.headers;
    let from = headers.from.first();
    let name = from.map_or("", Address::label);
    let name = start(name, LONGEST_NAME);
    let address = from.map_or(String::new(), |from| address_key(&from.email));
    let subject = start(&headers.subject, LONGEST_SUBJECT);
    step.prepare_cached(
        "INSERT INTO message(
            account, key, thread, message_id, from_name, from_address, subject, date, size
        ) VALUES (?1, ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?
    .execute(params![
        account,
        new.key,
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

fn add_contacts(step: &Transaction<'_>, id: i64, headers: &Headers) -> Result<(), StoreError> {
    let all = headers.to.iter().chain(&headers.cc).chain(&headers.bcc);
    for to in all.take(MOST_RECIPIENTS) {
        let name = start(to.name.as_deref().unwrap_or_default(), LONGEST_NAME);
        step.prepare_cached(
            "INSERT OR IGNORE INTO contact(message, address, name, name_key)
            VALUES (?1, ?2, ?3, ?4)",
        )?
        .execute(params![id, address_key(&to.email), name, name_key(&name)])?;
    }
    Ok(())
}

/// Two ways to write one address compare as equal.
pub(super) fn address_key(address: &str) -> String {
    start(address.trim(), LONGEST_ADDRESS).to_lowercase()
}

/// Two names that look the same on screen compare as equal: no case, no spaces,
/// no accents that are written in another way, nothing invisible.
pub(super) fn name_key(name: &str) -> String {
    let name = name.nfkc().flat_map(char::to_lowercase);
    name.filter(|c| c.is_alphanumeric()).collect()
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
    fn names_that_look_the_same_are_the_same() {
        let same = [
            "Mia Berger",
            "mia  berger",
            "M\u{200B}ia Berger",
            "Ｍia Berger",
        ];
        for name in same {
            assert_eq!(name_key(name), "miaberger", "{name:?}");
        }
        assert_eq!(name_key("Zoe\u{308}"), name_key("ZOË"));
    }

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
