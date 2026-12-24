//! What runs for each account: one connection that works and one that waits for
//! new mail.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_channel::{Receiver, Sender};
use barre_net::{Login, NetError, Server};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep, sleep_until};

use super::connect::Connect;
use super::report::Report;
use crate::log;
use crate::protocol::{AccountId, AccountState};
use crate::sync::{Backoff, Changes, Job, Mailbox, SyncError, Vault};

/// Folders other than the inbox are compared this often.
const FULL_PASS: Duration = Duration::from_secs(10 * 60);
/// After so long, a connection that ends was a good one.
pub(super) const STABLE: Duration = Duration::from_secs(60);
/// A busy server gets at least this long before the next sign-in.
const BUSY: Duration = Duration::from_secs(2 * 60);

#[derive(Clone)]
pub(super) struct Runner<C> {
    pub id: AccountId,
    pub run: u64,
    pub server: Server,
    pub login: Login,
    /// Whole messages since then are stored.
    pub since: i64,
    pub vault: Arc<Vault>,
    pub connect: C,
    pub jobs: Receiver<Job>,
    pub reports: Sender<Report>,
}

impl<C: Connect> Runner<C> {
    /// Runs until the account has to stop or the task is dropped.
    pub async fn run(self) {
        let mut backoff = Backoff::default();
        loop {
            let start = Instant::now();
            // After the computer slept, the connections are dead without
            // knowing it.
            let ended = tokio::select! {
                ended = self.work() => ended,
                () = woke_up() => {
                    log::note("woke up, connecting again");
                    backoff.reset();
                    continue;
                }
            };
            let Err(error) = ended else { continue };
            // Not after each sign-in that worked. A connection that breaks at
            // the same message each time would be opened every second.
            if start.elapsed() > STABLE {
                backoff.reset();
            }
            log::note(&format!("account {}: {}", self.id.0, log::describe(&error)));
            if let Some(state) = self.stops_with(&error) {
                self.report(Report::Stopped(self.id, self.run, state));
                return;
            }
            if !matches!(error, SyncError::Net(_)) {
                self.report(Report::Trouble(error.to_string()));
            }
            let wait = backoff.wait();
            if matches!(error, SyncError::Net(NetError::Busy)) {
                tokio::select! {
                    () = sleep(wait.max(BUSY)) => {}
                    () = self.turn_away() => {}
                }
                continue;
            }
            tokio::select! {
                () = sleep(wait) => {}
                // The user wants something, so do not let them wait.
                () = self.wanted() => {}
            }
        }
    }

    /// A state that trying again would not change.
    fn stops_with(&self, error: &SyncError) -> Option<AccountState> {
        match error {
            SyncError::Net(NetError::SignInRejected | NetError::SignInExpired) => {
                Some(AccountState::SignInExpired)
            }
            SyncError::Net(NetError::CertificateChanged { fingerprint }) => {
                Some(AccountState::CertificateChanged {
                    old: self.server.pinned.unwrap_or_default(),
                    new: *fingerprint,
                })
            }
            _ => None,
        }
    }

    /// Drops each job, so that whoever waits for one hears that it cannot be
    /// done.
    async fn turn_away(&self) {
        while self.jobs.recv().await.is_ok() {}
    }

    async fn wanted(&self) {
        while self.jobs.is_empty() {
            sleep(Duration::from_millis(200)).await;
        }
    }

    fn report(&self, report: Report) {
        // Fails only when the engine is going away.
        let _ = self.reports.try_send(report);
    }

    async fn open(&self) -> Result<C::Session, SyncError> {
        let session = self.connect.imap(self.server.clone(), self.login.clone());
        match session.await {
            Ok(session) => Ok(session),
            Err(error) => {
                let reason = matches!(
                    error,
                    NetError::BadCertificate { .. } | NetError::NoEncryption | NetError::Busy
                );
                let reason = reason.then(|| error.clone());
                self.report(Report::Offline(self.id, reason));
                // Whoever waits for a message hears that it cannot come.
                while self.jobs.try_recv().is_ok() {}
                Err(error.into())
            }
        }
    }

    async fn work(&self) -> Result<(), SyncError> {
        let session = self.open().await?;
        self.report(Report::Online(self.id));
        let id = self.id;
        self.vault
            .run(move |vault| Ok(vault.store().restart_changes(id)?))
            .await?;
        let mut mailbox = Mailbox::new(session, self.id, self.vault.clone(), self.jobs.clone());
        let progress = || self.report(Report::Changed);
        let first = !self.is_synced().await?;
        let changes = mailbox.sync_all(&progress).await?;
        self.take(&changes, !first);
        let arrived = Notify::new();
        tokio::try_join!(self.serve(mailbox, &arrived), self.listen(&arrived))?;
        Ok(())
    }

    async fn is_synced(&self) -> Result<bool, SyncError> {
        let id = self.id;
        self.vault
            .run(move |vault| Ok(vault.store().is_synced(id)?))
            .await
    }

    fn take(&self, changes: &Changes, announce: bool) {
        if announce && !changes.new.is_empty() {
            self.report(Report::New(changes.new.clone()));
        }
        for reason in &changes.refused {
            self.report(Report::Refused(reason.clone()));
        }
        self.report(Report::Changed);
    }

    /// The working connection: jobs first, then new mail, then the bodies.
    async fn serve(
        &self,
        mut mailbox: Mailbox<C::Session>,
        arrived: &Notify,
    ) -> Result<(), SyncError> {
        let progress = || self.report(Report::Changed);
        let mut next_pass = Instant::now() + FULL_PASS;
        let mut bodies = 0;
        let mut more = true;
        loop {
            let mut pass = Instant::now() >= next_pass;
            let push_at = mailbox.push_at();
            tokio::select! {
                biased;
                job = self.jobs.recv() => match job {
                    Ok(job) => pass |= mailbox.serve(job).await?,
                    Err(_) => return Ok(()),
                },
                () = sleep_until(push_at.unwrap_or(next_pass)), if push_at.is_some() => {
                    let refused = mailbox.push(&progress).await?;
                    self.take(&Changes { refused, ..Changes::default() }, false);
                }
                () = arrived.notified() => {
                    let changes = mailbox.sync_inbox(&progress).await?;
                    self.take(&changes, true);
                    more = true;
                }
                () = sleep_until(next_pass), if !more => pass = true,
                () = std::future::ready(()), if more => {
                    more = mailbox.fetch_next_body(self.since).await?;
                    bodies += 1;
                    // The previews appear in groups, not one by one.
                    if !more || bodies % 20 == 0 {
                        self.report(Report::Changed);
                    }
                }
            }
            if pass {
                let changes = mailbox.sync_all(&progress).await?;
                self.take(&changes, true);
                next_pass = Instant::now() + FULL_PASS;
                more = true;
            }
        }
    }
}

/// Ends when the clock jumped, which happens when the computer slept.
async fn woke_up() {
    const LOOK: Duration = Duration::from_secs(30);
    loop {
        let before = SystemTime::now();
        sleep(LOOK).await;
        if before.elapsed().is_ok_and(|slept| slept > LOOK * 3) {
            return;
        }
    }
}
