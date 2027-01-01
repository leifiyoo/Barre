//! Messages that leave a folder, and at last the store.

use rusqlite::params;

use super::{Store, StoreError};
use crate::protocol::{AccountId, FolderId, MessageId};

impl Store {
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
        self.db.execute(
            "DELETE FROM placement WHERE folder = ?1 AND uid > 0",
            [folder.0],
        )?;
        Ok(())
    }

    /// The new IMAP numbering and the removal of the old mappings must
    /// survive (or roll back) together. Local drafts have negative UIDs.
    pub(crate) fn reset_uid_validity(
        &mut self,
        folder: FolderId,
        validity: u32,
    ) -> Result<bool, StoreError> {
        let step = self.db.transaction()?;
        let discarded = step.execute(
            "DELETE FROM placement WHERE folder = ?1 AND uid > 0",
            [folder.0],
        )?;
        step.execute(
            "UPDATE folder SET uid_validity = ?2, uid_next = 0, modseq = NULL WHERE id = ?1",
            params![folder.0, validity],
        )?;
        step.commit()?;
        Ok(discarded > 0)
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
        const NOWHERE: &str = "(NOT EXISTS (SELECT 1 FROM placement WHERE message = message.id)
            AND NOT EXISTS (SELECT 1 FROM outgoing WHERE message = message.id))";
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
