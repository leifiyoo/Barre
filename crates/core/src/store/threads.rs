use std::collections::BTreeSet;

use barre_mime::Headers;
use rusqlite::{OptionalExtension, Transaction, params};

use super::StoreError;
use super::line::start;

/// A long discussion has some dozens. More only cost time.
const MOST_REFERENCES: usize = 100;
const LONGEST_ID: usize = 500;

/// Finds the conversation of a new message, or starts one.
///
/// Messages arrive in any order, newest first in the first sync. So an answer
/// also notes the ids it refers to, and a message that connects two
/// conversations makes them one.
pub(super) fn thread_of(
    step: &Transaction<'_>,
    account: i64,
    message: i64,
    headers: &Headers,
    gmail: Option<u64>,
) -> Result<i64, StoreError> {
    let names: BTreeSet<String> = match gmail {
        // Gmail knows better, and its answer never changes.
        Some(gmail) => [format!("gmail {gmail}")].into(),
        None => {
            // The last ones are the closest relatives.
            let references = headers.references.iter().rev().take(MOST_REFERENCES);
            let all = references.chain(&headers.in_reply_to);
            let all = all.chain(&headers.message_id);
            all.map(|id| start(id, LONGEST_ID)).collect()
        }
    };
    let mut threads = BTreeSet::new();
    for name in &names {
        let known: Option<i64> = step
            .prepare_cached("SELECT thread FROM mention WHERE account = ?1 AND name = ?2")?
            .query_row(params![account, name], |row| row.get(0))
            .optional()?;
        threads.extend(known);
    }
    let thread = threads.pop_first().unwrap_or(message);
    // A message that gets its headers late can have been muted on its own.
    let alone = (thread != message).then_some(message);
    for other in threads.iter().copied().chain(alone) {
        step.prepare_cached("UPDATE OR IGNORE muted SET thread = ?1 WHERE thread = ?2")?
            .execute([thread, other])?;
    }
    for other in threads {
        for table in ["message", "mention"] {
            step.prepare_cached(&format!("UPDATE {table} SET thread = ?1 WHERE thread = ?2"))?
                .execute([thread, other])?;
        }
    }
    for name in &names {
        step.prepare_cached(
            "INSERT OR IGNORE INTO mention(account, name, thread) VALUES (?1, ?2, ?3)",
        )?
        .execute(params![account, name, thread])?;
    }
    Ok(thread)
}

/// A mail that Barre wrote is in a conversation of its `Message-ID`. Gmail's
/// answers carry the number of Gmail's conversation instead, so once the server
/// names it, both become one.
pub(super) fn join_gmail(
    step: &Transaction<'_>,
    account: i64,
    message: i64,
    gmail: u64,
) -> Result<(), StoreError> {
    let name = format!("gmail {gmail}");
    let own: i64 = step
        .prepare_cached("SELECT thread FROM message WHERE id = ?1")?
        .query_row([message], |row| row.get(0))?;
    let known: Option<i64> = step
        .prepare_cached("SELECT thread FROM mention WHERE account = ?1 AND name = ?2")?
        .query_row(params![account, name], |row| row.get(0))
        .optional()?;
    match known {
        Some(known) if known != own => {
            step.prepare_cached("UPDATE OR IGNORE muted SET thread = ?1 WHERE thread = ?2")?
                .execute([known, own])?;
            for table in ["message", "mention"] {
                step.prepare_cached(&format!("UPDATE {table} SET thread = ?1 WHERE thread = ?2"))?
                    .execute([known, own])?;
            }
        }
        Some(_) => {}
        None => {
            step.prepare_cached("INSERT INTO mention(account, name, thread) VALUES (?1, ?2, ?3)")?
                .execute(params![account, name, own])?;
        }
    }
    Ok(())
}
