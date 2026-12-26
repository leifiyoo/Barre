//! Sends what waits in the outbox of an account, one mail after the other.

use std::sync::Arc;
use std::time::Duration;

use async_channel::{Receiver, Sender};
use barre_net::{Login, NetError, SendError, Server};
use tokio::time::sleep;

use super::connect::{Connect, changed_certificate};
use super::report::Report;
use super::tokens::SignIn;
use crate::log;
use crate::protocol::{AccountId, AccountState, MessageId, ServerAddress};
use crate::store::{Copy, Delay, Envelope};
use crate::sync::changes::now;
use crate::sync::{Job, SyncError, Vault};

/// Nothing is due earlier, so this is only a second look at the clock. The
/// computer may have slept.
const LOOK: u64 = 60;
/// So often a server may put a mail off before the user hears of it.
const MOST_TRIES: u32 = 8;
const NO_COPY: &str =
    "The mail was sent. This account has no folder for sent mail, so there is no copy.";
const DAMAGED: &str = "Barre can no longer read this mail on this computer.";

#[derive(Clone)]
pub(super) struct Outbox<C> {
    pub id: AccountId,
    /// Tells it apart from the outboxes of this account before.
    pub run: u64,
    pub server: Server,
    pub at: ServerAddress,
    pub sign_in: Arc<SignIn<C>>,
    pub copy: Copy,
    pub vault: Arc<Vault>,
    pub connect: C,
    /// Something new is in the outbox. Closed when the account stops.
    pub wake: Receiver<()>,
    pub jobs: Sender<Job>,
    pub reports: Sender<Report>,
}

impl<C: Connect> Outbox<C> {
    /// Ends between two mails, never in the middle of one: then nobody would
    /// know whether it was sent.
    pub async fn run(self) {
        while !self.wake.is_closed() {
            let id = self.id;
            let next = self
                .vault
                .run(move |vault| Ok(vault.store().next_outgoing(id)?));
            let wait = match next.await {
                Ok(Some((mail, due))) if due <= now() => {
                    if let Err(error) = self.send(mail).await {
                        self.trouble(&error);
                    }
                    continue;
                }
                Ok(Some((_, due))) => u64::try_from(due - now()).unwrap_or(0).clamp(1, LOOK),
                Ok(None) => LOOK,
                Err(error) => {
                    self.trouble(&error);
                    LOOK
                }
            };
            tokio::select! {
                _ = self.wake.recv() => {}
                () = sleep(Duration::from_secs(wait)) => {}
            }
        }
    }

    async fn send(&self, id: MessageId) -> Result<(), SyncError> {
        let begun = self.vault.run(move |vault| {
            let envelope = vault.store().begin_sending(id)?;
            let raw = match envelope {
                Some(_) => vault.files.read(id).unwrap_or_default(),
                None => None,
            };
            Ok((envelope, raw))
        });
        let (Some(envelope), raw) = begun.await? else {
            return Ok(());
        };
        let Some(mut raw) = raw else {
            return self.failed(id, DAMAGED.into()).await;
        };
        if envelope.planned {
            raw = match self.redate(id, raw).await {
                Ok(raw) => raw,
                // Left as it is, it would count as being sent until a restart.
                Err(error) => {
                    self.put_off(id, pause(envelope.offline)).await?;
                    return Err(error);
                }
            };
        }
        // Without these lines nobody could tell a mail that was sent from one that
        // still waits.
        self.note("sending a mail");
        let to = recipients(&envelope);
        let sent = match self.hand_over(id, &envelope.from, &to, &raw).await {
            Ok(sent) => sent,
            Err(error) => return self.without_token(id, &envelope, &error).await,
        };
        let copy = self.copy;
        match sent {
            Ok(()) => {
                self.note("the server took the mail");
                let store = move |vault: &Vault| Ok(vault.store().sent(id, copy)?);
                if !self.vault.run(store).await? {
                    self.report(Report::Refused(NO_COPY.into()));
                }
                self.report(Report::Changed);
                self.ask(match copy {
                    Copy::Ours => Job::Push,
                    Copy::Theirs => Job::SyncNow,
                });
                Ok(())
            }
            Err(SendError::Unsure) => {
                log::note("a mail may have been sent, looking for it");
                self.vault
                    .run(move |vault| Ok(vault.store().send_unsure(id)?))
                    .await?;
                self.ask(Job::SyncNow);
                Ok(())
            }
            Err(SendError::Net(NetError::CertificateChanged { fingerprint })) => {
                log::note("the server for sending shows another certificate");
                self.put_off(id, pause(0)).await?;
                let state = changed_certificate(&self.server, fingerprint);
                self.report(Report::Stopped(self.id, self.run, state));
                Ok(())
            }
            Err(error) => match delay(&error) {
                Some(Delay::Server) if envelope.tries >= MOST_TRIES => {
                    log::note("a mail was put off too often");
                    self.failed(id, error.to_string()).await
                }
                Some(why) => {
                    log::note("a mail could not be sent yet");
                    let due = now()
                        + pause(match why {
                            Delay::Server => envelope.tries,
                            Delay::Network => envelope.offline,
                        });
                    self.vault
                        .run(move |vault| Ok(vault.store().send_later(id, due, why)?))
                        .await
                }
                None => {
                    log::note("a mail was refused");
                    self.failed(id, error.to_string()).await
                }
            },
        }
    }

    /// A mail that waited for its time is dated when it goes, here as well as
    /// at the recipient.
    async fn redate(&self, id: MessageId, raw: Vec<u8>) -> Result<Vec<u8>, SyncError> {
        self.vault
            .run(move |vault| {
                let now = now();
                let raw = barre_mime::redate(&raw, now);
                vault.files.write(id, &raw)?;
                vault.store().date_now(id, now)?;
                Ok(raw)
            })
            .await
    }

    /// The mail did not get as far as its server, so nothing is wrong with it.
    async fn without_token(
        &self,
        id: MessageId,
        envelope: &Envelope,
        error: &NetError,
    ) -> Result<(), SyncError> {
        log::note("a mail waits for the sign-in");
        self.put_off(id, pause(envelope.offline)).await?;
        let state = match error {
            NetError::SignInExpired => AccountState::SignInExpired,
            NetError::NotOffered => AccountState::NotOffered,
            _ => return Ok(()),
        };
        self.report(Report::Stopped(self.id, self.run, state));
        Ok(())
    }

    /// Back into the outbox, for a reason that is not the mail itself.
    async fn put_off(&self, id: MessageId, seconds: i64) -> Result<(), SyncError> {
        let due = now() + seconds;
        let later = move |vault: &Vault| Ok(vault.store().send_later(id, due, Delay::Network)?);
        self.vault.run(later).await
    }

    /// The outer error is about getting a token, before the server was asked.
    async fn hand_over(
        &self,
        id: MessageId,
        from: &str,
        to: &[String],
        raw: &[u8],
    ) -> Result<Result<(), SendError>, NetError> {
        let send = async |login: &Login| {
            let begin = self.begin(id);
            self.connect
                .smtp(&self.server, login, from, to, raw, begin)
                .await
        };
        let login = self.sign_in.login(&self.at).await?;
        let first = send(&login).await;
        // It says so before it gets the text.
        let Err(SendError::Net(NetError::SignInExpired)) = first else {
            return Ok(first);
        };
        Ok(match self.sign_in.another(&self.at, &login).await? {
            Some(login) => send(&login).await,
            None => first,
        })
    }

    /// Writes down that the server gets the text now. False if that did not work:
    /// then it must not get it.
    async fn begin(&self, id: MessageId) -> bool {
        self.note("the server gets the text of the mail");
        let noted = self
            .vault
            .run(move |vault| Ok(vault.store().send_started(id)?))
            .await;
        if let Err(error) = &noted {
            self.trouble(error);
        }
        noted.is_ok()
    }

    async fn failed(&self, id: MessageId, reason: String) -> Result<(), SyncError> {
        self.vault
            .run(move |vault| Ok(vault.store().send_failed(id, &reason)?))
            .await?;
        self.report(Report::Changed);
        Ok(())
    }

    fn note(&self, what: &str) {
        log::note(&format!("account {}: {what}", self.id.0));
    }

    fn trouble(&self, error: &SyncError) {
        log::note(&log::describe(error));
        self.report(Report::Trouble(error.to_string()));
    }

    fn report(&self, report: Report) {
        // Fails only when the engine is going away.
        let _ = self.reports.try_send(report);
    }

    /// Lost if the account just stopped. It looks by itself when it starts.
    fn ask(&self, job: Job) {
        let _ = self.jobs.try_send(job);
    }
}

/// Everybody who gets the mail, once.
fn recipients(envelope: &Envelope) -> Vec<String> {
    let people = &envelope.people;
    let mut all = Vec::new();
    for one in people.to.iter().chain(&people.cc).chain(&people.bcc) {
        // It was checked before the mail was taken over. If not, the server
        // refuses it and names it.
        let address = barre_mime::mailbox(one).unwrap_or_else(|_| one.email.clone());
        if !all.contains(&address) {
            all.push(address);
        }
    }
    all
}

/// Whether trying again later can help.
fn delay(error: &SendError) -> Option<Delay> {
    match error {
        SendError::Later(_) | SendError::Net(NetError::Busy) => Some(Delay::Server),
        SendError::Net(NetError::Unreachable | NetError::Timeout) | SendError::Stopped => {
            Some(Delay::Network)
        }
        _ => None,
    }
}

/// Seconds until the next try: half a minute at first, 15 minutes at most.
fn pause(tries: u32) -> i64 {
    (30 << tries.min(5)).min(15 * 60)
}

/// These put a mail into the sent folder themselves. A second copy from Barre
/// would show it twice.
pub(super) fn copy_at(host: &str) -> Copy {
    let host = host.to_ascii_lowercase();
    match host.as_str() {
        "smtp.gmail.com" | "smtp.googlemail.com" => Copy::Theirs,
        _ => Copy::Ours,
    }
}
