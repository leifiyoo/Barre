use barre_mime::{Address, Headers};
use rusqlite::{Transaction, params};

use super::line::{LONGEST_NAME, address_key, start};
use super::look::{look, shows_other_address};
use super::{Store, StoreError};
use crate::protocol::MessageId;

const MOST_RECIPIENTS: usize = 200;
const MOST_SUGGESTED: usize = 5;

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

    /// Everything in the inboxes that one of the addresses sent.
    pub fn inbox_mail_from(&self, senders: &[String]) -> Result<Vec<MessageId>, StoreError> {
        let mut one = self.db.prepare_cached(
            "SELECT DISTINCT m.id FROM message m JOIN placement p ON p.message = m.id
                JOIN folder f ON f.id = p.folder
            WHERE m.from_address = ?1 AND p.deleted = 0 AND f.role = '\"Inbox\"'",
        )?;
        let mut found = Vec::new();
        for sender in senders {
            let rows = one.query_map([address_key(sender)], |row| Ok(MessageId(row.get(0)?)))?;
            for id in rows {
                found.push(id?);
            }
        }
        Ok(found)
    }

    /// People whose address, or a word of whose name, starts like this. Those
    /// the user wrote to come first, most often first, then those who wrote.
    pub fn people_like(&self, words: &str) -> Result<Vec<Address>, StoreError> {
        let words = words.trim().to_lowercase();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let mut all = self.db.prepare_cached(
            "SELECT address, name, count(*), max(message) FROM (
                SELECT address, name, message FROM contact ORDER BY name <> '', message
            ) GROUP BY address ORDER BY 3 DESC, 4 DESC",
        )?;
        let mut rows = all.query([])?;
        let mut found = Vec::new();
        while found.len() < MOST_SUGGESTED
            && let Some(row) = rows.next()?
        {
            let (address, name): (String, String) = (row.get(0)?, row.get(1)?);
            if starts_like(&address, &name, &words) {
                found.push(Address {
                    name: (!name.is_empty()).then_some(name),
                    email: address,
                });
            }
        }
        if found.len() < MOST_SUGGESTED {
            self.add_senders(&words, &mut found)?;
        }
        Ok(found)
    }

    /// Fills up with people who wrote to the user. Not from spam or trash, no
    /// address that takes no answer, and nobody who looks like somebody else.
    fn add_senders(&self, words: &str, found: &mut Vec<Address>) -> Result<(), StoreError> {
        // Reading the table in one go needs far fewer pages than going through it
        // in the order of the senders.
        let mut all = self.db.prepare_cached(
            "SELECT from_address, from_name, count(*), max(date) FROM message NOT INDEXED
            GROUP BY from_address ORDER BY 3 DESC, 4 DESC",
        )?;
        let mut kept = self.db.prepare_cached(
            "SELECT 1 FROM message m JOIN placement p ON p.message = m.id
                JOIN folder f ON f.id = p.folder
            WHERE m.from_address = ?1 AND p.deleted = 0
                AND (f.role IS NULL OR f.role IN ('\"Inbox\"', '\"Archive\"', '\"All\"'))",
        )?;
        let mut rows = all.query([])?;
        while found.len() < MOST_SUGGESTED
            && let Some(row) = rows.next()?
        {
            let (sender, name): (String, String) = (row.get(0)?, row.get(1)?);
            let address = address_key(&sender);
            let silent = ["noreply", "no-reply", "donotreply"];
            if address.is_empty()
                || !starts_like(&address, &name, words)
                || silent.iter().any(|part| address.contains(part))
                || found.iter().any(|one| one.email == address)
                || !kept.exists([&sender])?
                || self.is_borrowed(&name, &sender)?
            {
                continue;
            }
            found.push(Address {
                name: (!name.is_empty()).then_some(name),
                email: address,
            });
        }
        Ok(())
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

/// Whether the address, or a word of the name, starts like this.
fn starts_like(address: &str, name: &str, words: &str) -> bool {
    let name = name.to_lowercase();
    address.starts_with(words)
        || name.starts_with(words)
        || name.split_whitespace().any(|part| part.starts_with(words))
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
