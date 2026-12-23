use barre_mime::Message;
use rusqlite::{OptionalExtension, params};

use super::messages::{address_key, name_key, start};
use super::{FolderPlace, Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId};

const LONGEST_PREVIEW: usize = 200;
/// Longer mails are found by their beginning.
const LONGEST_SEARCH_TEXT: usize = 200_000;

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
    pub draft: bool,
}

const LOCATION: &str = "SELECT p.message, f.id, f.account, f.path, p.uid, m.size
    FROM placement p JOIN folder f ON f.id = p.folder JOIN message m ON m.id = p.message";

impl Store {
    /// The next messages to store for offline use: those since `since`, the
    /// inbox first, then the newest. Spam and trash are read only when opened.
    pub fn missing_bodies(
        &self,
        account: AccountId,
        since: i64,
        largest: u32,
        limit: usize,
    ) -> Result<Vec<Location>, StoreError> {
        let mut all = self.db.prepare_cached(&format!(
            "{LOCATION}
            WHERE f.account = ?1 AND p.date >= ?2 AND p.deleted = 0 AND m.size <= ?3
                AND (f.role IS NULL OR f.role NOT IN ('\"Trash\"', '\"Spam\"'))
                AND NOT EXISTS (SELECT 1 FROM body WHERE message = p.message)
            GROUP BY p.message
            ORDER BY f.role IS NOT '\"Inbox\"', p.date DESC LIMIT ?4"
        ))?;
        let all = all.query_map(params![account.0, since, largest, limit], location)?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    /// `None` if the message is in no folder any more.
    pub fn location(&self, message: MessageId) -> Result<Option<Location>, StoreError> {
        let mut one = self
            .db
            .prepare_cached(&format!("{LOCATION} WHERE p.message = ?1 LIMIT 1"))?;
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
        let words: Vec<_> = message.text.split_whitespace().take(60).collect();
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
            step.prepare_cached("INSERT OR REPLACE INTO body(message, problem) VALUES (?1, NULL)")?
                .execute([id.0])?;
            step.prepare_cached("UPDATE message_search SET text = ?2 WHERE rowid = ?1")?
                .execute(params![id.0, start(&message.text, LONGEST_SEARCH_TEXT)])?;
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

    pub fn facts(&self, id: MessageId) -> Result<Option<MessageFacts>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT account, from_name, from_address,
                EXISTS (SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
                    WHERE p.message = message.id AND f.role = '\"Drafts\"')
            FROM message WHERE id = ?1",
        )?;
        let facts = one.query_row([id.0], |row| {
            Ok(MessageFacts {
                account: AccountId(row.get(0)?),
                from_name: row.get(1)?,
                from_address: row.get(2)?,
                draft: row.get(3)?,
            })
        });
        Ok(facts.optional()?)
    }

    /// Whether the sender of a message is somebody the user knows: written to
    /// before, or not the first mail. A name that belongs to another address the
    /// user writes to makes the sender a stranger again.
    pub fn is_known_sender(&self, id: MessageId) -> Result<bool, StoreError> {
        let Some(facts) = self.facts(id)? else {
            return Ok(false);
        };
        let address = address_key(&facts.from_address);
        let written = "SELECT 1 FROM contact WHERE address = ?1";
        if self.db.prepare_cached(written)?.exists([&address])? {
            return Ok(true);
        }
        // The name can also be the address of somebody else.
        let borrowed = "SELECT 1 FROM contact
            WHERE (name_key = ?1 AND ?1 <> '') OR address = ?2";
        let names = [name_key(&facts.from_name), address_key(&facts.from_name)];
        if facts.from_name != facts.from_address
            && self.db.prepare_cached(borrowed)?.exists(names)?
        {
            return Ok(false);
        }
        let earlier = "SELECT 1 FROM message m
            WHERE m.from_address = ?1 AND m.id <> ?2
                AND m.date < (SELECT date FROM message WHERE id = ?2)
                AND EXISTS (SELECT 1 FROM placement p JOIN folder f ON f.id = p.folder
                    WHERE p.message = m.id AND p.deleted = 0
                        AND (f.role IS NULL OR f.role NOT IN ('\"Trash\"', '\"Spam\"')))";
        let mut earlier = self.db.prepare_cached(earlier)?;
        Ok(earlier.exists(params![address, id.0])?)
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
