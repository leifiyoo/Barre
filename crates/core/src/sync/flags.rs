use barre_net::{FolderState, MailSession, UidRange};

use super::{Mailbox, SyncError};
use crate::store::{FolderPlace, SyncState};

/// Without `CONDSTORE` nobody says what changed. The newest messages change
/// most often, so only they are compared each time.
const NEWEST: usize = 1_000;

impl<S: MailSession> Mailbox<S> {
    /// Takes over the flags that changed since the last time. True if any did.
    pub(super) async fn sync_flags(
        &mut self,
        place: &FolderPlace,
        before: SyncState,
        now: FolderState,
        here: &[u32],
    ) -> Result<bool, SyncError> {
        let (uids, since) = match (before.modseq, now.highest_modseq) {
            (Some(before), Some(now)) if before == now => return Ok(false),
            (Some(before), Some(_)) => (UidRange::From(1), Some(before)),
            _ if self.compared.contains(&place.path) => {
                let newest = here.get(here.len().saturating_sub(NEWEST)..);
                (UidRange::List(newest.unwrap_or(here).to_vec()), None)
            }
            _ => (UidRange::From(1), None),
        };
        let flags = self.session.flags(uids, since).await?;
        if !self.compared.contains(&place.path) {
            self.compared.push(place.path.clone());
        }
        let folder = place.id;
        self.vault
            .run(move |vault| Ok(vault.store().set_flags(folder, &flags)?))
            .await
    }
}
