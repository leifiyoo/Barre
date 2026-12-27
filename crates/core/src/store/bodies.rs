use barre_mime::{Headers, Message};
use rusqlite::{OptionalExtension, Transaction, params};

use super::accounts::to_json;
use super::attachments::list_files;
use super::faces::note_proof;
use super::line::{line_of, start};
use super::lists::note_list;
use super::people::add_contacts;
use super::search::recipients_of;
use super::threads::thread_of;
use super::{FolderPlace, Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId, Role};

const LONGEST_PREVIEW: usize = 200;
/// Longer mails are found by their beginning.
const LONGEST_SEARCH_TEXT: usize = 200_000;

/// After so many failures a message is left alone in the background. One could
/// end the connection each time.
const MOST_TRIES: u32 = 3;

/// Where to get a message from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub message: MessageId,
    pub folder: FolderPlace,
    pub uid: u32,
    /// Of the whole message, in bytes.
    pub size: u32,
}

/// Whether the whole message is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyState {
    Missing,
    Stored,
    /// It cannot be read, with the reason.
    Problem(String),
}

/// What the store knows about a message besides its line in the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageFacts {
    pub account: AccountId,
    pub from_name: String,
    pub from_address: String,
    /// The user can go on writing it.
    pub draft: bool,
    pub spam: bool,
}

const LOCATION: &str = "SELECT p.message, f.id, f.account, f.path, p.uid, m.size
    FROM placement p JOIN folder f ON f.id = p.folder JOIN message m ON m.id = p.message";

impl Store {
    /// The next messages to store for offline use: those since `since`, the
    /// inbox first, then the newest. One that failed comes after all others.
    /// Spam and trash are read only when opened.
    pub fn missing_bodies(
        &self,
        account: AccountId,
        since: i64,
        largest: u32,
        limit: usize,
    ) -> Result<Vec<MessageId>, StoreError> {
        let mut all = self.db.prepare_cached(&format!(
            "SELECT p.message
            FROM placement p JOIN folder f ON f.id = p.folder JOIN message m ON m.id = p.message
            WHERE f.account = ?1 AND p.date >= ?2 AND p.deleted = 0 AND m.size <= ?3
                AND m.tries < {MOST_TRIES}
                AND (f.role IS NULL OR f.role NOT IN ('\"Trash\"', '\"Spam\"'))
                AND NOT EXISTS (SELECT 1 FROM body WHERE message = p.message)
            GROUP BY p.message
            ORDER BY m.tries, f.role IS NOT '\"Inbox\"', f.role IS NOT '\"Sent\"',
                p.date DESC LIMIT ?4"
        ))?;
        let edges = params![account.0, since, largest, limit];
        let all = all.query_map(edges, |row| Ok(MessageId(row.get(0)?)))?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// Counts a try to get a message in the background, and tells where it is.
    /// `None` if it came here meanwhile, or is in no folder any more.
    pub fn try_body(&self, id: MessageId) -> Result<Option<Location>, StoreError> {
        if self.body_state(id)? != BodyState::Missing {
            return Ok(None);
        }
        self.db
            .prepare_cached("UPDATE message SET tries = tries + 1 WHERE id = ?1")?
            .execute([id.0])?;
        self.location(id)
    }

    /// Gives every message a new chance.
    pub fn forget_tries(&self) -> Result<(), StoreError> {
        self.db
            .execute("UPDATE message SET tries = 0 WHERE tries > 0", [])?;
        Ok(())
    }

    /// `None` if the message is in no folder any more.
    pub fn location(&self, message: MessageId) -> Result<Option<Location>, StoreError> {
        let mut one = self.db.prepare_cached(&format!(
            "{LOCATION} WHERE p.message = ?1 AND p.uid > 0 LIMIT 1"
        ))?;
        Ok(one.query_row([message.0], location).optional()?)
    }

    pub fn body_state(&self, message: MessageId) -> Result<BodyState, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT problem FROM body WHERE message = ?1")?;
        let found: Option<Option<String>> =
            one.query_row([message.0], |row| row.get(0)).optional()?;
        Ok(match found {
            None => BodyState::Missing,
            Some(None) => BodyState::Stored,
            Some(Some(problem)) => BodyState::Problem(problem),
        })
    }

    /// Notes that the message is stored, and what the list and the search show
    /// of its text.
    pub fn set_body(&mut self, id: MessageId, message: &Message) -> Result<(), StoreError> {
        let new = barre_mime::new_text(&message.text);
        let words: Vec<_> = new.split_whitespace().take(60).collect();
        let step = self.db.transaction()?;
        let known = step
            .prepare_cached("UPDATE message SET preview = ?2, attachments = ?3 WHERE id = ?1")?
            .execute(params![
                id.0,
                start(&words.join(" "), LONGEST_PREVIEW),
                !message.attachments.is_empty()
            ])?;
        // The message may have been deleted while it was read.
        if known > 0 {
            fill_headers(&step, id.0, &message.headers)?;
            note_proof(&step, id.0, Some(&message.headers))?;
            note_list(&step, id.0, message.headers.unsubscribe.as_ref())?;
            list_files(&step, id, &message.attachments)?;
            step.prepare_cached("INSERT OR REPLACE INTO body(message, problem) VALUES (?1, NULL)")?
                .execute([id.0])?;
            step.prepare_cached(
                "UPDATE message_search SET text = ?2, recipients = ?3 WHERE rowid = ?1",
            )?
            .execute(params![
                id.0,
                start(&message.text, LONGEST_SEARCH_TEXT),
                recipients_of(&message.headers)
            ])?;
        }
        Ok(step.commit()?)
    }

    /// Notes that the message cannot be read, so the sync leaves it alone.
    pub fn set_body_problem(&self, id: MessageId, problem: &str) -> Result<(), StoreError> {
        self.db.execute(
            "INSERT OR REPLACE INTO body(message, problem)
            SELECT id, ?2 FROM message WHERE id = ?1",
            params![id.0, problem],
        )?;
        Ok(())
    }

    /// Fetch the message again, because its file is gone or damaged.
    pub fn forget_body(&self, id: MessageId) -> Result<(), StoreError> {
        self.db
            .execute("DELETE FROM body WHERE message = ?1", [id.0])?;
        Ok(())
    }

    /// What answers name it by.
    pub fn message_id(&self, id: MessageId) -> Result<Option<String>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT message_id FROM message WHERE id = ?1")?;
        let name = one.query_row([id.0], |row| row.get(0)).optional()?;
        Ok(name.flatten())
    }

    pub fn facts(&self, id: MessageId) -> Result<Option<MessageFacts>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT account, from_name, from_address,
                EXISTS (SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
                    WHERE p.message = message.id AND f.role = '\"Drafts\"')
                OR EXISTS (SELECT 1 FROM outgoing
                    WHERE message = message.id AND state = 'Failed'),
                EXISTS (SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
                    WHERE p.message = message.id AND p.deleted = 0 AND f.role = '\"Spam\"')
            FROM message WHERE id = ?1",
        )?;
        let facts = one.query_row([id.0], |row| {
            Ok(MessageFacts {
                account: AccountId(row.get(0)?),
                from_name: row.get(1)?,
                from_address: row.get(2)?,
                draft: row.get(3)?,
                spam: row.get(4)?,
            })
        });
        Ok(facts.optional()?)
    }
}

fn location(row: &rusqlite::Row<'_>) -> rusqlite::Result<Location> {
    Ok(Location {
        message: MessageId(row.get(0)?),
        folder: FolderPlace {
            id: FolderId(row.get(1)?),
            account: AccountId(row.get(2)?),
            path: row.get(3)?,
            role: None,
        },
        uid: row.get(4)?,
        size: row.get(5)?,
    })
}

/// For a message whose headers could not be read when it was new.
fn fill_headers(step: &Transaction<'_>, id: i64, headers: &Headers) -> Result<(), StoreError> {
    let (name, address, subject) = line_of(headers);
    let filled = step
        .prepare_cached(
            "UPDATE message SET from_name = ?2, from_address = ?3, subject = ?4, message_id = ?5
            WHERE id = ?1 AND from_name = '' AND from_address = '' AND subject = ''
                AND message_id IS NULL",
        )?
        .execute(params![id, name, address, subject, headers.message_id])?;
    if filled == 0 {
        return Ok(());
    }
    step.prepare_cached("UPDATE message_search SET sender = ?2, subject = ?3 WHERE rowid = ?1")?
        .execute(params![id, format!("{name} {address}"), subject])?;
    // Gmail named the conversation already.
    let alone = "SELECT account FROM message WHERE id = ?1
        AND NOT EXISTS (SELECT 1 FROM mention WHERE thread = message.thread)";
    let account: Option<i64> = step
        .prepare_cached(alone)?
        .query_row([id], |row| row.get(0))
        .optional()?;
    if let Some(account) = account {
        let thread = thread_of(step, account, id, headers, None)?;
        step.prepare_cached("UPDATE message SET thread = ?2 WHERE id = ?1")?
            .execute([id, thread])?;
    }
    let sent = "SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
        WHERE p.message = ?1 AND f.role = ?2";
    if step
        .prepare_cached(sent)?
        .exists(params![id, to_json(&Role::Sent)?])?
    {
        add_contacts(step, id, headers)?;
    }
    Ok(())
}
