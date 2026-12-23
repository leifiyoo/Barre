use barre_mime::Headers;
use rusqlite::{Transaction, params};

use super::look::{look, shows_other_address};
use super::messages::{LONGEST_NAME, address_key, start};
use super::{Store, StoreError};
use crate::protocol::MessageId;

const MOST_RECIPIENTS: usize = 200;

impl Store {
    /// Whether the sender of a message is somebody the user knows: written to
    /// before, or not the first mail. A name that belongs to another address the
    /// user writes to makes the sender a stranger again.
    pub fn is_known_sender(&self, id: MessageId) -> Result<bool, StoreError> {
        let Some(facts) = self.facts(id)? else {
            return Ok(false);
        };
        let address = address_key(&facts.from_address);
        if address.is_empty() {
            return Ok(false);
        }
        let written = "SELECT 1 FROM contact WHERE address = ?1";
        if self.db.prepare_cached(written)?.exists([&address])? {
            return Ok(true);
        }
        if self.is_borrowed(&facts.from_name, &facts.from_address)? {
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

    /// Whether a sender looks like somebody else. Asked only for addresses that
    /// the user never wrote to.
    fn is_borrowed(&self, name: &str, address: &str) -> Result<bool, StoreError> {
        let known = "SELECT 1 FROM contact
            WHERE (?1 <> '' AND (name_look = ?1 OR address_look = ?1)) OR address_look = ?2";
        Ok(shows_other_address(name, address)
            || self
                .db
                .prepare_cached(known)?
                .exists([look(name), look(address)])?)
    }
}

pub(super) fn has_contacts(step: &Transaction<'_>, id: i64) -> Result<bool, StoreError> {
    let mut one = step.prepare_cached("SELECT 1 FROM contact WHERE message = ?1")?;
    Ok(one.exists([id])?)
}

pub(super) fn add_contacts(
    step: &Transaction<'_>,
    id: i64,
    headers: &Headers,
) -> Result<(), StoreError> {
    let all = headers.to.iter().chain(&headers.cc).chain(&headers.bcc);
    for to in all.take(MOST_RECIPIENTS) {
        let name = start(to.name.as_deref().unwrap_or_default(), LONGEST_NAME);
        let address = address_key(&to.email);
        step.prepare_cached(
            "INSERT OR IGNORE INTO contact(message, address, address_look, name_look, name)
            VALUES (?1, ?2, ?3, ?4, ?5)",
        )?
        .execute(params![id, address, look(&address), look(&name), name])?;
    }
    Ok(())
}
