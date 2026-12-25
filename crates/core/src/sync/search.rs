//! Asks the server for mail that this computer knows only by its headers.

use barre_net::{MailSession, NetError, SearchFor};
use tokio::sync::oneshot;

use super::{Mailbox, Progress, SyncError};
use crate::protocol::{MessageId, Role};
use crate::store::FolderPlace;

/// Of each folder, the newest. Nobody reads more.
const MOST: usize = 500;

impl<S: MailSession> Mailbox<S> {
    /// Between two folders it does what is waiting. True if all folders should be
    /// compared. The answer is `None` if the server refused to search anywhere.
    pub(super) async fn search(
        &mut self,
        wanted: &SearchFor,
        done: oneshot::Sender<Option<Vec<MessageId>>>,
        progress: Progress<'_>,
    ) -> Result<bool, SyncError> {
        let account = self.account;
        let places = self
            .vault
            .run(move |vault| Ok(vault.store().places(account)?))
            .await?;
        let places = worth_searching(places);
        let (mut found, mut compare) = (Vec::new(), false);
        let mut answered = places.is_empty();
        for place in places {
            // The user looks for something else, or was tired of waiting.
            if done.is_closed() {
                return Ok(compare);
            }
            let uids = match self.look_into(&place, wanted).await {
                // The others may still have it.
                Err(SyncError::Net(NetError::Refused(_) | NetError::Gone)) => continue,
                uids => uids?,
            };
            answered = true;
            let newest = uids.len().saturating_sub(MOST);
            let uids = uids.into_iter().skip(newest).collect::<Vec<_>>();
            let here = self
                .vault
                .run(move |vault| Ok(vault.store().messages_at(place.id, &uids)?));
            found.extend(here.await?);
            compare |= self.serve_jobs(progress).await?;
        }
        // Fails if nobody waits any more.
        let _ = done.send(answered.then_some(found));
        Ok(compare)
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
