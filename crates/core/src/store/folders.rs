use std::collections::HashSet;

use barre_net::RemoteFolder;
use rusqlite::{OptionalExtension, params};

use super::accounts::{from_json, to_json};
use super::rescue::end_folders;
use super::written::settle_drafts;
use super::{Store, StoreError};
use crate::protocol::{AccountId, Folder, FolderId, Role};

/// Where a folder is on the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderPlace {
    pub id: FolderId,
    pub account: AccountId,
    pub path: String,
    pub role: Option<Role>,
}

/// How far a folder was read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SyncState {
    /// 0 before the first time.
    pub uid_validity: u32,
    /// All messages below were seen.
    pub uid_next: u32,
    pub modseq: Option<u64>,
}

impl Store {
    /// Takes over the folders of the server. One that is gone there goes here
    /// too, but nothing that only this computer has.
    pub fn set_folders(
        &mut self,
        account: AccountId,
        folders: &[RemoteFolder],
    ) -> Result<(), StoreError> {
        let step = self.db.transaction()?;
        let mut known: HashSet<String> = step
            .prepare("SELECT path FROM folder WHERE account = ?1")?
            .query_map([account.0], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        for (position, folder) in folders.iter().enumerate() {
            known.remove(&folder.path);
            step.execute(
                "INSERT INTO folder(account, path, name, role, position)
                VALUES (?1, ?2, ?3, ?4, ?5)
                ON CONFLICT(account, path) DO UPDATE
                    SET name = excluded.name, role = excluded.role, position = excluded.position",
                params![
                    account.0,
                    folder.path,
                    folder.name,
                    folder
                        .role
                        .map(|role| to_json(&Role::from(role)))
                        .transpose()?,
                    position,
                ],
            )?;
        }
        // The folder for drafts that only this computer has.
        known.remove("");
        end_folders(&step, account, known)?;
        settle_drafts(&step, account)?;
        Ok(step.commit()?)
    }

    /// The server renamed it. The mail in it stays as it is here.
    pub fn rename_folder(&self, id: FolderId, path: &str) -> Result<(), StoreError> {
        // The listing that follows writes the readable name.
        self.db
            .prepare_cached("UPDATE folder SET path = ?2 WHERE id = ?1")?
            .execute(params![id.0, path])?;
        Ok(())
    }

    /// For the sidebar: folders with a role first, then the order of the server.
    pub fn folders(&self, account: AccountId) -> Result<Vec<Folder>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT id, name, role,
                (SELECT count(*) FROM placement
                WHERE folder = folder.id AND seen = 0 AND deleted = 0
                    AND (folder.role IS NOT '\"Inbox\"'
                        OR message NOT IN (SELECT message FROM snooze WHERE woke IS NULL)))
            FROM folder WHERE account = ?1 ORDER BY position",
        )?;
        let all = all.query_map([account.0], |row| {
            Ok(Folder {
                id: FolderId(row.get(0)?),
                name: row.get(1)?,
                role: optional_role(row, 2)?,
                unread: row.get(3)?,
            })
        })?;
        let mut all: Vec<_> = all.collect::<Result<_, _>>()?;
        all.sort_by_key(|folder| folder.role.map_or(u8::MAX, |role| role as u8));
        Ok(all)
    }

    pub fn places(&self, account: AccountId) -> Result<Vec<FolderPlace>, StoreError> {
        let mut all = self.db.prepare_cached(
            "SELECT id, account, path, role FROM folder
            WHERE account = ?1 AND path <> '' ORDER BY position",
        )?;
        let all = all.query_map([account.0], place)?;
        Ok(all.collect::<Result<_, _>>()?)
    }

    pub fn place(&self, id: FolderId) -> Result<Option<FolderPlace>, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT id, account, path, role FROM folder WHERE id = ?1")?;
        Ok(one.query_row([id.0], place).optional()?)
    }

    pub fn sync_state(&self, folder: FolderId) -> Result<SyncState, StoreError> {
        let mut one = self
            .db
            .prepare_cached("SELECT uid_validity, uid_next, modseq FROM folder WHERE id = ?1")?;
        let state = one.query_row([folder.0], |row| {
            Ok(SyncState {
                uid_validity: row.get(0)?,
                uid_next: row.get(1)?,
                modseq: row.get(2)?,
            })
        });
        Ok(state.optional()?.unwrap_or_default())
    }

    pub fn set_sync_state(&self, folder: FolderId, state: SyncState) -> Result<(), StoreError> {
        self.db
            .prepare_cached(
                "UPDATE folder SET uid_validity = ?2, uid_next = ?3, modseq = ?4 WHERE id = ?1",
            )?
            .execute(params![
                folder.0,
                state.uid_validity,
                state.uid_next,
                state.modseq
            ])?;
        Ok(())
    }
}

fn place(row: &rusqlite::Row<'_>) -> rusqlite::Result<FolderPlace> {
    Ok(FolderPlace {
        id: FolderId(row.get(0)?),
        account: AccountId(row.get(1)?),
        path: row.get(2)?,
        role: optional_role(row, 3)?,
    })
}

fn optional_role(row: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<Option<Role>> {
    match row.get_ref(column)? {
        rusqlite::types::ValueRef::Null => Ok(None),
        _ => from_json(row, column).map(Some),
    }
}

impl From<barre_net::Role> for Role {
    fn from(role: barre_net::Role) -> Self {
        match role {
            barre_net::Role::Inbox => Self::Inbox,
            barre_net::Role::Sent => Self::Sent,
            barre_net::Role::Drafts => Self::Drafts,
            barre_net::Role::Archive => Self::Archive,
            barre_net::Role::Trash => Self::Trash,
            barre_net::Role::Spam => Self::Spam,
            barre_net::Role::All => Self::All,
            barre_net::Role::Flagged => Self::Flagged,
        }
    }
}
