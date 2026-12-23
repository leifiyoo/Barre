use std::collections::HashSet;

use barre_net::{MailSession, NetError, UidRange};

use super::{Changes, Mailbox, Progress, SyncError};
use crate::store::{FolderPlace, SyncState};

/// Messages in one step. Small enough to show the first ones within seconds.
const BATCH: usize = 200;

impl<S: MailSession> Mailbox<S> {
    /// Brings one folder up to date.
    pub async fn sync_folder(
        &mut self,
        place: &FolderPlace,
        progress: Progress<'_>,
    ) -> Result<Changes, SyncError> {
        let now = self.select(&place.path).await?;
        let folder = place.id;
        let (before, here) = self
            .vault
            .run(move |vault| {
                let store = vault.store();
                let mut before = store.sync_state(folder)?;
                if before.uid_validity != now.uid_validity {
                    store.clear_folder(folder)?;
                    // Saved right away. If the connection drops, the next try
                    // goes on where this one stopped.
                    before = SyncState {
                        uid_validity: now.uid_validity,
                        ..SyncState::default()
                    };
                    store.set_sync_state(folder, before)?;
                }
                Ok((before, store.uids(folder)?))
            })
            .await?;
        let mut changes = Changes::default();
        if !here.is_empty() {
            changes.any |= self.sync_flags(place, before, now, &here).await?;
        }
        let mut count = here.len();
        // More than that come in batches below.
        let few = now.uid_next.saturating_sub(before.uid_next) as usize <= BATCH;
        if before.uid_next > 0 && now.uid_next != before.uid_next && few {
            let news = self
                .session
                .headers(UidRange::From(before.uid_next))
                .await?;
            count += news.len();
            self.store_headers(place, news, &mut changes).await?;
        }
        // Something is missing here, or was removed there.
        if before.uid_next == 0 || !few || count != now.exists as usize {
            self.compare(place, &mut changes, progress).await?;
        }
        let after = SyncState {
            uid_validity: now.uid_validity,
            uid_next: now.uid_next,
            modseq: now.highest_modseq,
        };
        if after != before {
            self.vault
                .run(move |vault| Ok(vault.store().set_sync_state(folder, after)?))
                .await?;
        }
        if changes.any {
            // Something newer could come first now.
            self.background.start_over();
            progress();
        }
        Ok(changes)
    }

    /// Goes back to a folder after something else was done in between.
    pub(super) async fn reopen(&mut self, place: &FolderPlace) -> Result<(), SyncError> {
        if self.open.as_ref() == Some(&place.path) {
            return Ok(());
        }
        let now = self.select(&place.path).await?;
        let folder = place.id;
        let known = self
            .vault
            .run(move |vault| Ok(vault.store().sync_state(folder)?))
            .await?;
        if known.uid_validity == now.uid_validity {
            return Ok(());
        }
        // Everything read so far is outdated. The next pass starts over.
        self.open = None;
        Err(NetError::Gone.into())
    }

    /// Compares the whole folder, then fetches what is missing, newest first.
    async fn compare(
        &mut self,
        place: &FolderPlace,
        changes: &mut Changes,
        progress: Progress<'_>,
    ) -> Result<(), SyncError> {
        let there = self.session.uids().await?;
        let folder = place.id;
        let (mut missing, removed) = self
            .vault
            .run(move |vault| {
                let mut store = vault.store();
                let here = store.uids(folder)?;
                let on_server: HashSet<_> = there.iter().copied().collect();
                let known: HashSet<_> = here.iter().copied().collect();
                let removed: Vec<_> = here
                    .into_iter()
                    .filter(|uid| !on_server.contains(uid))
                    .collect();
                store.remove_uids(folder, &removed)?;
                let missing = there.into_iter().filter(|uid| !known.contains(uid));
                Ok((missing.collect::<Vec<_>>(), !removed.is_empty()))
            })
            .await?;
        changes.any |= removed;
        missing.sort_unstable();
        for batch in missing.rchunks(BATCH) {
            let news = self.session.headers(UidRange::List(batch.to_vec())).await?;
            self.store_headers(place, news, changes).await?;
            progress();
            self.serve_jobs().await?;
            self.reopen(place).await?;
        }
        Ok(())
    }
}
