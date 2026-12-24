//! Asks the server for mail that this computer knows only by its headers.

use barre_net::{MailSession, NetError, SearchFor};

use super::{Mailbox, SyncError};
use crate::protocol::{MessageId, Role};
use crate::store::FolderPlace;

/// Of each folder, the newest. Nobody reads more.
const MOST: usize = 500;

impl<S: MailSession> Mailbox<S> {
    pub(super) async fn search(&mut self, wanted: &SearchFor) -> Result<Vec<MessageId>, SyncError> {
        let account = self.account;
        let places = self
            .vault
            .run(move |vault| Ok(vault.store().places(account)?))
            .await?;
        let mut found = Vec::new();
        for place in worth_searching(places) {
            let uids = match self.look_into(&place, wanted).await {
                // The others may still have it.
                Err(SyncError::Net(NetError::Refused(_) | NetError::Gone)) => continue,
                uids => uids?,
            };
            let newest = uids.len().saturating_sub(MOST);
            let uids = uids.into_iter().skip(newest).collect::<Vec<_>>();
            let here = self
                .vault
                .run(move |vault| Ok(vault.store().messages_at(place.id, &uids)?));
            found.extend(here.await?);
        }
        Ok(found)
    }

    async fn look_into(
        &mut self,
        place: &FolderPlace,
        wanted: &SearchFor,
    ) -> Result<Vec<u32>, SyncError> {
        self.reopen(place).await?;
        Ok(self.session.search(wanted).await?)
    }
}

/// Mail that was thrown away is not looked for. With "All mail", one folder is
/// enough.
fn worth_searching(places: Vec<FolderPlace>) -> Vec<FolderPlace> {
    let all = places.iter().find(|place| place.role == Some(Role::All));
    if let Some(all) = all {
        return vec![all.clone()];
    }
    let gone = [Some(Role::Trash), Some(Role::Spam), Some(Role::Flagged)];
    let kept = places.into_iter();
    kept.filter(|place| !gone.contains(&place.role) && !place.path.is_empty())
        .collect()
}
