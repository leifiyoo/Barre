//! What runs for each account: one connection that works and one that waits for
//! new mail.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_channel::{Receiver, Sender};
use barre_net::{NetError, Server};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep, sleep_until};

use super::connect::{Connect, changed_certificate};
use super::report::Report;
use super::tokens::SignIn;
use crate::log;
use crate::protocol::{AccountId, AccountState, ServerAddress};
use crate::sync::changes::now;
use crate::sync::{Backoff, Changes, Job, Mailbox, SyncError, Vault};

/// The working connection asks this often whether the inbox changed, so new mail
/// shows even if the server does not tell: iCloud forgets it now and then. It
/// stays signed in, so this is one small command.
const GLANCE: Duration = match cfg!(test) {
    true => Duration::from_millis(200),
    false => Duration::from_secs(3),
};
/// The inbox is compared this often, with the flags that a glance can miss.
const LOOK: Duration = match cfg!(test) {
    true => Duration::from_secs(2),
    false => Duration::from_secs(60),
};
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
    pub at: ServerAddress,
    pub sign_in: Arc<SignIn<C>>,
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
            SyncError::Net(NetError::NotOffered) => Some(AccountState::NotOffered),
            SyncError::Net(NetError::CertificateChanged { fingerprint }) => {
                Some(changed_certificate(&self.server, *fingerprint))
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

    /// Signs in, with a new token if the server does not take the old one.
    pub(super) async fn session(&self) -> Result<C::Session, NetError> {
        let login = self.sign_in.login(&self.at).await?;
        let first = self.connect.imap(self.server.clone(), login.clone()).await;
        let Err(NetError::SignInExpired) = first else {
            return first;
        };
        match self.sign_in.another(&self.at, &login).await? {
            Some(login) => self.connect.imap(self.server.clone(), login).await,
            None => first,
        }
    }

    async fn open(&self) -> Result<C::Session, SyncError> {
        match self.session().await {
            Ok(session) => Ok(session),
            Err(error) => {
                let reason = matches!(
                    error,
                    NetError::BadCertificate { .. }
                        | NetError::NoEncryption
                        | NetError::Busy
                        | NetError::NoToken(_)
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
        let given_up = self
            .vault
            .run(move |vault| Ok(vault.store().restart_changes(id, now())?));
        for sentence in given_up.await? {
            self.report(Report::Refused(sentence));
        }
        let mailbox = Mailbox::new(session, self.id, self.vault.clone(), self.jobs.clone());
        let mut open = Open {
            // In a new account, all of it is old mail.
            announce: self.is_synced().await?,
            runner: self,
            mailbox,
        };
        let progress = || self.report(Report::Changed);
        let changes = open.mailbox.sync_all(&progress).await?;
        open.tell(&changes);
        open.announce = true;
        let arrived = Notify::new();
        tokio::try_join!(self.serve(&mut open, &arrived), self.listen(&arrived))?;
        Ok(())
    }

    async fn is_synced(&self) -> Result<bool, SyncError> {
        let id = self.id;
        self.vault
            .run(move |vault| Ok(vault.store().is_synced(id)?))
            .await
    }

    /// The working connection: jobs first, then new mail, then the bodies.
    async fn serve(&self, open: &mut Open<'_, C>, arrived: &Notify) -> Result<(), SyncError> {
        let progress = || self.report(Report::Changed);
        let mut next_pass = Instant::now() + FULL_PASS;
        let mut next_look = Instant::now() + LOOK;
        let mut next_glance = Instant::now() + GLANCE;
        let mut bodies = 0;
        let mut more = true;
        loop {
            let mut pass = Instant::now() >= next_pass;
            let push_at = open.mailbox.push_at();
            tokio::select! {
                biased;
                job = self.jobs.recv() => match job {
                    Ok(job) => pass |= open.mailbox.serve(job).await?,
                    Err(_) => return Ok(()),
                },
                () = sleep_until(push_at.unwrap_or(next_pass)), if push_at.is_some() => {
                    let changes = open.mailbox.push(&progress).await?;
                    open.tell(&changes);
                }
                () = arrived.notified() => {
                    let changes = open.mailbox.sync_inbox(&progress).await?;
                    open.tell(&changes);
                    next_look = Instant::now() + LOOK;
                    more = true;
                }
                () = sleep_until(next_look) => {
                    let changes = open.mailbox.sync_inbox(&progress).await?;
                    // Mostly there is nothing, and then nothing is drawn again.
                    if changes != Changes::default() {
                        open.tell(&changes);
                        more = true;
                    }
                    next_look = Instant::now() + LOOK;
                }
                () = sleep_until(next_glance) => {
                    let changes = open.mailbox.glance_inbox(&progress).await?;
                    if changes != Changes::default() {
                        open.tell(&changes);
                        more = true;
                    }
                    next_glance = Instant::now() + GLANCE;
                }
                () = sleep_until(next_pass), if !more => pass = true,
                () = std::future::ready(()), if more => {
                    more = open.mailbox.fetch_next_body(self.since).await?;
                    bodies += 1;
                    // The previews appear in groups, not one by one.
                    if !more || bodies % 20 == 0 {
                        self.report(Report::Changed);
                    }
                }
            }
            if pass {
                let changes = open.mailbox.sync_all(&progress).await?;
                open.tell(&changes);
                next_pass = Instant::now() + FULL_PASS;
                next_look = Instant::now() + LOOK;
                more = true;
            }
        }
    }
}

/// A connection that works. When it ends, for whatever reason, the user still
/// hears what it found.
struct Open<'a, C: Connect> {
    runner: &'a Runner<C>,
    mailbox: Mailbox<C::Session>,
    announce: bool,
}

impl<C: Connect> Open<'_, C> {
    fn tell(&self, changes: &Changes) {
        if self.announce && !changes.new.is_empty() {
            let (id, count) = (self.runner.id.0, changes.new.len());
            log::note(&format!("account {id}: {count} new in the inbox"));
            self.runner.report(Report::New(changes.new.clone()));
        }
        for reason in &changes.refused {
            self.runner.report(Report::Refused(reason.clone()));
        }
        self.runner.report(Report::Changed);
    }
}

impl<C: Connect> Drop for Open<'_, C> {
    fn drop(&mut self) {
        let rest = self.mailbox.take_found();
        if rest != Changes::default() {
            self.tell(&rest);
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
