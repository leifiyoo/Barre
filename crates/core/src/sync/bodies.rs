use std::collections::VecDeque;

use barre_mime::{Message, ParseOptions};
use barre_net::{MailSession, NetError};

use super::{Mailbox, SyncError, Vault};
use crate::notify::MOST as MOST_TOLD;
use crate::protocol::{KeepOffline, MessageId};
use crate::providers::trusted_authserv;
use crate::sandbox::WorkerError;
use crate::store::{BodyState, Location};

/// Providers accept at most 50 MB, and the connection stops there too.
pub const LARGEST_BODY: u32 = 50 * 1024 * 1024;
const TOO_LARGE: &str = "This message is larger than 50 MB and cannot be shown.";

/// So much of a message is asked for at once. New mail and what the user opens
/// come between two parts.
pub(super) const PART: u32 = 1024 * 1024;
/// So many messages are looked up at once.
const AHEAD: usize = 100;
/// After so many refusals in a row it is not about the messages.
const MOST_REFUSED: usize = 3;
/// A larger new mail is announced without the start of its text, so that the
/// notification does not wait for it.
const QUICK: u32 = 5 * PART;

/// The download of the messages that should be here offline.
#[derive(Default)]
pub(super) struct Background {
    queue: VecDeque<MessageId>,
    /// The start of a message.
    begun: Option<Download>,
    /// Refusals in a row.
    refused: usize,
}

impl Background {
    pub fn start_over(&mut self) {
        self.queue.clear();
    }
}

struct Download {
    from: Location,
    bytes: Vec<u8>,
}

impl Download {
    fn new(from: Location) -> Self {
        Self {
            from,
            bytes: Vec::new(),
        }
    }
}

/// How far a download is after one more part.
enum Step {
    More,
    Whole,
    /// The message is not on the server any more.
    Gone,
    /// Its size was a lie.
    TooLarge,
}

impl<S: MailSession> Mailbox<S> {
    /// Fetches a part of the next message that should be here offline. False if
    /// there is none left, or if the server wants to be left alone for a while.
    pub async fn fetch_next_body(&mut self, since: i64) -> Result<bool, SyncError> {
        let begun = self.background.begun.take();
        let next = match begun {
            Some(begun) => Some(begun),
            None => self.next_body(since).await?.map(Download::new),
        };
        let Some(mut next) = next else {
            return Ok(false);
        };
        match self.load(&mut next).await {
            Ok(Step::More) => self.background.begun = Some(next),
            Ok(step) => self.finish(next, step).await?,
            Err(SyncError::Net(NetError::Refused(_))) => {
                self.background.refused += 1;
                if self.background.refused >= MOST_REFUSED {
                    self.background = Background::default();
                    return Ok(false);
                }
                return Ok(true);
            }
            Err(error) => return Err(self.explain(&next.from, error).await?),
        }
        self.background.refused = 0;
        Ok(true)
    }

    /// Fetches new mail before it is announced, so that the notification can say
    /// how it starts. With more than a notification each, none of them does.
    pub async fn read_ahead(&mut self, new: &[MessageId]) -> Result<(), SyncError> {
        if new.len() > MOST_TOLD {
            return Ok(());
        }
        for &id in new {
            let from = self.vault.run(move |vault| {
                let store = vault.store();
                Ok(match store.body_state(id)? {
                    BodyState::Missing => store.location(id)?,
                    _ => None,
                })
            });
            if let Some(from) = from.await?.filter(|from| from.size <= QUICK) {
                self.fetch_body(&from).await?;
            }
        }
        Ok(())
    }

    async fn next_body(&mut self, since: i64) -> Result<Option<Location>, SyncError> {
        let account = self.account;
        let mut queue = std::mem::take(&mut self.background.queue);
        let (next, queue) = self
            .vault
            .run(move |vault| {
                let store = vault.store();
                if queue.is_empty() {
                    queue = store
                        .missing_bodies(account, since, LARGEST_BODY, AHEAD)?
                        .into();
                }
                while let Some(id) = queue.pop_front() {
                    if let Some(next) = store.try_body(id)? {
                        return Ok((Some(next), queue));
                    }
                }
                Ok((None, queue))
            })
            .await?;
        self.background.queue = queue;
        Ok(next)
    }

    /// Fetches one message that the user waits for, and stores it.
    pub async fn fetch_body(&mut self, from: &Location) -> Result<(), SyncError> {
        if from.size > LARGEST_BODY {
            return self.note(from.message, TOO_LARGE).await;
        }
        let mut begun = self.background.begun.take();
        let mut download = match begun.take_if(|begun| begun.from == *from) {
            Some(begun) => begun,
            None => Download::new(from.clone()),
        };
        self.background.begun = begun;
        loop {
            match self.load(&mut download).await {
                Ok(Step::More) => {}
                Ok(step) => return self.finish(download, step).await,
                Err(SyncError::Net(error @ NetError::Refused(_))) => {
                    return self.note(from.message, &error.to_string()).await;
                }
                Err(error) => return Err(self.explain(from, error).await?),
            }
        }
    }

    async fn load(&mut self, download: &mut Download) -> Result<Step, SyncError> {
        self.reopen(&download.from.folder).await?;
        let start = u32::try_from(download.bytes.len()).unwrap_or(u32::MAX);
        let part = self.session.body_part(download.from.uid, start, PART).await;
        let part = match part {
            Err(NetError::Gone) => return Ok(Step::Gone),
            part => part?,
        };
        download.bytes.extend(part.bytes);
        Ok(match part.last {
            _ if download.bytes.len() > LARGEST_BODY as usize => Step::TooLarge,
            true => Step::Whole,
            false => Step::More,
        })
    }

    async fn finish(&mut self, download: Download, step: Step) -> Result<(), SyncError> {
        let Download { from, bytes } = download;
        let id = from.message;
        match step {
            Step::More => Ok(()),
            Step::Whole => {
                let store = move |vault: &Vault| store_body(vault, id, bytes);
                self.vault.run(store).await
            }
            Step::Gone => {
                let (folder, uid) = (from.folder.id, from.uid);
                self.vault
                    .run(move |vault| Ok(vault.store().remove_uids(folder, &[uid])?))
                    .await
            }
            Step::TooLarge => self.note(id, TOO_LARGE).await,
        }
    }

    /// Notes what the user should know about an error that ends the connection.
    async fn explain(&mut self, from: &Location, error: SyncError) -> Result<SyncError, SyncError> {
        if matches!(error, SyncError::Net(NetError::TooLarge)) {
            self.note(from.message, TOO_LARGE).await?;
        }
        Ok(error)
    }

    async fn note(&mut self, id: MessageId, problem: &str) -> Result<(), SyncError> {
        let problem = problem.to_owned();
        self.vault
            .run(move |vault| Ok(vault.store().set_body_problem(id, &problem)?))
            .await
    }
}

/// Writes the message to its file first. If Barre ends in between, it is just
/// fetched again.
fn store_body(vault: &Vault, id: MessageId, raw: Vec<u8>) -> Result<(), SyncError> {
    vault.files.write(id, &raw)?;
    let options = {
        let store = vault.store();
        let account = store.facts(id)?.map(|facts| facts.account);
        let servers = account.map(|account| store.servers(account)).transpose()?;
        let host = servers.flatten().map(|servers| servers.imap.host);
        host.map_or_else(ParseOptions::default, |host| checks_of(&host))
    };
    match vault.reader.parse(raw, options) {
        Ok(message) => Ok(vault.store().set_body(id, &message)?),
        Err(WorkerError::Start(_)) => Err(SyncError::Worker),
        // A hostile mail can take the full 10 seconds. It gets them once.
        Err(error) => Ok(vault.store().set_body_problem(id, &error.to_string())?),
    }
}

/// Reads what the provider with this server found out about a sender.
pub(crate) fn checks_of(imap_host: &str) -> ParseOptions {
    let names = trusted_authserv(imap_host).iter();
    ParseOptions {
        trusted_authserv: names.map(ToString::to_string).collect(),
        ..ParseOptions::default()
    }
}

impl Vault {
    /// The stored message as the reader shows it. `None` if it has to be fetched
    /// first. It is read again each time, so a changed setting applies at once.
    pub fn read_body(
        &self,
        id: MessageId,
        options: ParseOptions,
    ) -> Result<Option<Result<Message, WorkerError>>, SyncError> {
        let raw = match self.raw(id) {
            Ok(raw) => raw,
            // The server still has it.
            Err(crate::store::StoreError::FileDamaged) => None,
            Err(error) => return Err(error.into()),
        };
        let Some(raw) = raw else {
            let store = self.store();
            if store.body_state(id)? == BodyState::Stored {
                store.forget_body(id)?;
            }
            return Ok(None);
        };
        Ok(Some(self.reader.parse(raw, options)))
    }
}

/// Messages since then are stored on this computer.
pub fn offline_since(keep: KeepOffline, now: i64) -> i64 {
    const DAY: i64 = 24 * 60 * 60;
    match keep {
        KeepOffline::Month => now - 31 * DAY,
        KeepOffline::Year => now - 366 * DAY,
        KeepOffline::Everything => i64::MIN,
    }
}
