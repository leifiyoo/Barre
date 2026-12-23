//! What happens to the messages of a folder that the server no longer has.

use rusqlite::{Transaction, params};

use super::StoreError;
use super::accounts::to_json;
use super::actions::place_before;
use super::waiting::restore;
use super::written::{drafts_folder, folder_of};
use crate::protocol::{AccountId, Role};

/// Deletes folders with what was only in them on the server. A mail that no
/// server has yet moves to the folder that is used for it now, and a message
/// that was on its way into such a folder comes back.
pub(super) fn end_folders(
    step: &Transaction<'_>,
    account: AccountId,
    paths: impl IntoIterator<Item = String>,
) -> Result<(), StoreError> {
    let mut gone: Vec<(i64, Option<String>)> = Vec::new();
    for path in paths {
        let place = params![account.0, path];
        gone.push(
            step.prepare_cached("SELECT id, role FROM folder WHERE account = ?1 AND path = ?2")?
                .query_row(place, |row| Ok((row.get(0)?, row.get(1)?)))?,
        );
        // Nothing may be moved into it from here on.
        step.prepare_cached("UPDATE folder SET role = NULL WHERE account = ?1 AND path = ?2")?
            .execute(place)?;
    }
    for (folder, role) in &gone {
        for action in column(step, "SELECT id FROM action WHERE target = ?1", *folder)? {
            restore(step, action)?;
        }
        let only_here = "SELECT DISTINCT a.message FROM action a
            WHERE a.folder = ?1 AND a.kind = 'Append'
                AND NOT EXISTS (SELECT 1 FROM placement p
                    WHERE p.message = a.message AND p.folder = ?1 AND p.uid > 0)";
        for message in column(step, only_here, *folder)? {
            if let Some(to) = new_place(step, message, role.as_deref())? {
                carry(step, message, *folder, to)?;
            }
        }
    }
    for (folder, _) in gone {
        step.prepare_cached("DELETE FROM folder WHERE id = ?1")?
            .execute([folder])?;
    }
    Ok(())
}

/// Where a mail goes whose folder with this role is gone. `None` if it was
/// thrown away and there is no trash any more.
fn new_place(
    step: &Transaction<'_>,
    message: i64,
    role: Option<&str>,
) -> Result<Option<i64>, StoreError> {
    let is = |other: Role| -> Result<bool, StoreError> { Ok(role == Some(&to_json(&other)?)) };
    if is(Role::Drafts)? {
        return drafts_folder(step, message).map(Some);
    }
    if is(Role::Trash)? {
        return folder_of(step, message, Role::Trash);
    }
    if is(Role::Sent)?
        && let Some(folder) = folder_of(step, message, Role::Sent)?
    {
        return Ok(Some(folder));
    }
    // The user finds it there.
    folder_of(step, message, Role::Inbox)
}

fn carry(step: &Transaction<'_>, message: i64, from: i64, to: i64) -> Result<(), StoreError> {
    place_before(step, message, to, Some(from))?;
    // It may be on its way out of the folder already.
    step.prepare_cached(
        "UPDATE placement SET deleted =
            (SELECT max(deleted) FROM placement WHERE message = ?1 AND folder = ?2)
        WHERE message = ?1 AND folder = ?3 AND uid < 0",
    )?
    .execute([message, from, to])?;
    step.prepare_cached("UPDATE action SET folder = ?3 WHERE message = ?1 AND folder = ?2")?
        .execute([message, from, to])?;
    Ok(())
}

fn column(step: &Transaction<'_>, query: &str, folder: i64) -> Result<Vec<i64>, StoreError> {
    let mut all = step.prepare_cached(query)?;
    let all = all.query_map([folder], |row| row.get(0))?;
    Ok(all.collect::<Result<_, _>>()?)
}
