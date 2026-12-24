//! Changes that the server was asked for when the connection ended.
//!
//! One that breaks the connection each time would keep the account from ever
//! getting further.

use rusqlite::{Transaction, params};

use super::waiting::restore;
use super::{Store, StoreError};
use crate::protocol::AccountId;

/// After so many lost connections it is most likely the change.
const MOST: u32 = 4;
/// Something that the server does not take is offered again after this.
pub(crate) const LATER: i64 = 10 * 60;

const TAKEN_BACK: &str = "The connection ended 4 times while the server was asked for a change. \
    Barre took the change back.";
const NOT_UPLOADED: &str = "The connection ended 4 times while a mail was uploaded. \
    It stays on this computer, and Barre tries again every 10 minutes.";

impl Store {
    /// Nobody knows how far these came when the connection ended. Returns what
    /// the user should hear.
    pub fn restart_changes(
        &mut self,
        account: AccountId,
        now: i64,
    ) -> Result<Vec<String>, StoreError> {
        let step = self.db.transaction()?;
        let cut_off: Vec<(i64, bool, u32)> = step
            .prepare_cached(
                "UPDATE action SET doing = 2, tries = tries + 1
                WHERE doing = 1 AND folder IN (SELECT id FROM folder WHERE account = ?1)
                RETURNING id, kind = 'Append', tries",
            )?
            .query_map([account.0], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<_, _>>()?;
        let mut said = Vec::new();
        for (action, upload, tries) in cut_off {
            if tries < MOST {
                continue;
            }
            let sentence = if upload {
                put_off(&step, action, now + LATER)?;
                NOT_UPLOADED
            } else {
                restore(&step, action)?;
                TAKEN_BACK
            };
            // An upload is tried on and on, but the user hears of it once.
            if tries == MOST && !said.iter().any(|one| one == sentence) {
                said.push(sentence.to_owned());
            }
        }
        step.commit()?;
        Ok(said)
    }
}

/// Uploads a mail later. If it was replaced meanwhile, nobody needs it any more.
pub(super) fn put_off(step: &Transaction<'_>, action: i64, until: i64) -> Result<(), StoreError> {
    let dropped = step
        .prepare_cached(
            "DELETE FROM action WHERE id = ?1 AND kind = 'Append'
                AND EXISTS (SELECT 1 FROM action a
                    WHERE a.message = action.message AND a.folder = action.folder
                        AND a.kind = 'Remove')",
        )?
        .execute([action])?;
    if dropped == 0 {
        step.prepare_cached("UPDATE action SET due = ?2 WHERE id = ?1")?
            .execute(params![action, until])?;
    }
    Ok(())
}
