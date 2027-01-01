use std::collections::HashSet;

use barre_net::{FolderState, MailSession, NetError, UidRange};

use super::{Mailbox, Progress, SyncError};
use crate::protocol::Role;
use crate::store::{FolderPlace, SyncState};

/// Messages in one step. Small enough to show the first ones within seconds.
const BATCH: usize = 200;

impl<S: MailSession> Mailbox<S> {
    /// Brings one folder up to date.
    pub async fn sync_folder(
        &mut self,
        place: &FolderPlace,
        progress: Progress<'_>,
    ) -> Result<(), SyncError> {
        let folder = place.id;
        let (now, before, here) = self.look_at(place, progress).await?;
        let mut changed = false;
        if !here.is_empty() {
            changed |= self.sync_flags(place, before, now, &here).await?;
        }
        let mut news = Vec::new();
        // More than that come in batches below.
        let few = now.uid_next.saturating_sub(before.uid_next) as usize <= BATCH;
        if before.uid_next > 0 && now.uid_next != before.uid_next && few {
            news = self
                .session
                .headers(UidRange::From(before.uid_next))
                .await?;
        }
        // Something is missing here, or was removed there. What was removed goes
        // first: a message that went away and came back would be two otherwise.
        let mut missing = Vec::new();
        if before.uid_next == 0 || !few || here.len() + news.len() != now.exists as usize {
            missing = self.compare(place, &mut changed).await?;
            let fetched: HashSet<_> = news.iter().map(|one| one.uid).collect();
            missing.retain(|uid| !fetched.contains(uid));
        }
        self.store_headers(place, news, &mut changed).await?;
        self.fetch_headers(place, missing, &mut changed, progress)
            .await?;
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
        changed |= self
            .vault
            .run(move |vault| Ok(vault.store().drop_unconfirmed(folder)?))
            .await?;
        if place.role == Some(Role::Inbox) {
            self.inbox_seen = Some(now);
        }
        if changed {
            self.found.any = true;
            // Something newer could come first now.
            self.background.start_over();
            progress();
        }
        Ok(())
    }

    /// Opens a folder, and forgets what is here if the server numbered it anew.
    async fn look_at(
        &mut self,
        place: &FolderPlace,
        progress: Progress<'_>,
    ) -> Result<(FolderState, SyncState, Vec<u32>), SyncError> {
        let now = self.select(&place.path).await?;
        let folder = place.id;
        let (before, here, discarded) = self
            .vault
            .run(move |vault| {
                let mut store = vault.store();
                let mut before = store.sync_state(folder)?;
                let mut discarded = false;
                if before.uid_validity != now.uid_validity {
                    discarded = store.reset_uid_validity(folder, now.uid_validity)?;
                    before = SyncState {
                        uid_validity: now.uid_validity,
                        ..SyncState::default()
                    };
                }
                Ok((before, store.uids(folder)?, discarded))
            })
            .await?;
        if discarded {
            // Even an empty replacement mailbox has changed. Tell the UI
            // before a later network error can interrupt this pass.
            self.found.any = true;
            self.background.start_over();
            progress();
        }
        Ok((now, before, here))
    }

    /// The newest messages of a folder that was never read whole, so that it
    /// has something to show while the older mail of other folders still comes.
    pub(super) async fn first_look(
        &mut self,
        place: &FolderPlace,
        progress: Progress<'_>,
    ) -> Result<(), SyncError> {
        let folder = place.id;
        let known = self
            .vault
            .run(move |vault| Ok(vault.store().sync_state(folder)?))
            .await?;
        if known.uid_next > 0 {
            return Ok(());
        }
        let (_, _, here) = self.look_at(place, progress).await?;
        let mut newest = self.session.uids().await?;
        newest.sort_unstable();
        newest.drain(..newest.len().saturating_sub(BATCH));
        // The store returns sorted UIDs, so a large partial mailbox does
        // not need a full scan for each of the newest headers.
        newest.retain(|uid| here.binary_search(uid).is_err());
        if newest.is_empty() {
            return Ok(());
        }
        let news = self.session.headers(UidRange::List(newest)).await?;
        let mut changed = false;
        self.store_headers(place, news, &mut changed).await?;
        self.found.any = true;
        progress();
        Ok(())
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

    /// Compares the whole folder and forgets what was removed there. Returns
    /// what is missing here.
    async fn compare(
        &mut self,
        place: &FolderPlace,
        changed: &mut bool,
    ) -> Result<Vec<u32>, SyncError> {
        let there = self.session.uids().await?;
        let folder = place.id;
        let (missing, removed) = self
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
        *changed |= removed;
        Ok(missing)
    }

    /// Fetches the headers of these messages, newest first.
    async fn fetch_headers(
        &mut self,
        place: &FolderPlace,
        mut missing: Vec<u32>,
        changed: &mut bool,
        progress: Progress<'_>,
    ) -> Result<(), SyncError> {
        missing.sort_unstable();
        for batch in missing.rchunks(BATCH) {
            let news = self.session.headers(UidRange::List(batch.to_vec())).await?;
            self.store_headers(place, news, changed).await?;
            progress();
            self.serve_jobs(progress).await?;
            self.reopen(place).await?;
        }
        Ok(())
    }
}
