//! Opens a message: from this computer if it is there, else from the server.

use std::collections::HashMap;
use std::sync::Arc;

use async_channel::Sender;
use barre_mime::{Block, ImageRef, Message, ParseOptions};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot};

use super::connect::Connect;
use super::run::Core;
use crate::log;
use crate::protocol::{AccountId, Event, MessageId, Notice, Opened, Settings};
use crate::store::{BodyState, People};
use crate::sync::{Job, SyncError, Vault};

/// Each picture is read by a process of its own.
const MOST_PICTURES: usize = 100;
/// Processes that read for the window at the same time.
pub(super) const MOST_READERS: usize = 3;
const NOT_HERE: &str =
    "This message is not on this computer yet, and the mail server cannot be reached.";

impl<C: Connect> Core<C> {
    pub fn open_message(&mut self, id: MessageId) {
        if let Some(before) = self.opening.take() {
            before.abort();
        }
        let opening = Opening {
            id,
            views: self.views.clone(),
            jobs: self
                .running
                .iter()
                .map(|(id, one)| (*id, one.jobs.clone()))
                .collect(),
            settings: self.settings.clone(),
            events: self.events.clone(),
            readers: self.readers.clone(),
        };
        self.opening = Some(tokio::spawn(opening.run()));
    }
}

struct Opening {
    id: MessageId,
    views: Arc<Vault>,
    jobs: HashMap<AccountId, Sender<Job>>,
    settings: Settings,
    events: Sender<Event>,
    readers: Arc<Semaphore>,
}

impl Opening {
    async fn run(self) {
        let failed = match self.open().await {
            Ok(None) => return,
            Ok(Some(sentence)) => sentence,
            Err(error) => {
                log::note(&log::describe(&error));
                error.to_string()
            }
        };
        self.emit(Event::Notice(Notice::Error(failed)));
    }

    fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }

    /// A sentence for the user if it cannot be shown.
    async fn open(&self) -> Result<Option<String>, SyncError> {
        let id = self.id;
        let known = self.views.run(move |views| {
            let store = views.store();
            let facts = store.facts(id)?;
            let servers = facts.as_ref().map(|facts| store.servers(facts.account));
            Ok((
                facts,
                servers.transpose()?.flatten(),
                store.is_known_sender(id)?,
                store.people(id)?,
            ))
        });
        let (Some(facts), servers, known_sender, people) = known.await? else {
            return Ok(Some("This message is no longer on the server.".into()));
        };
        let options = ParseOptions {
            trusted_authserv: servers
                .map_or_else(Vec::new, |servers| trusted_authserv(&servers.imap.host)),
            strip_tracking: self.settings.strip_tracking,
        };
        let mut read = self.read(options.clone()).await?;
        if read.is_none() {
            let (done, answer) = oneshot::channel();
            let asked = self.jobs.get(&facts.account);
            let asked = asked.is_some_and(|jobs| jobs.try_send(Job::Fetch(id, done)).is_ok());
            if !asked || answer.await.is_err() {
                return Ok(Some(NOT_HERE.into()));
            }
            read = self.read(options).await?;
        }
        let mut message = match read {
            Some(Ok(message)) => message,
            Some(Err(sentence)) => return Ok(Some(sentence)),
            None => return self.why_not().await.map(Some),
        };
        // The mail itself has no blind copies, and a draft only finished addresses.
        if let Some(People { to, cc, bcc }) = people {
            let headers = &mut message.headers;
            (headers.to, headers.cc, headers.bcc) = (to, cc, bcc);
        }
        let trusted = &self.settings.trusted_senders;
        let trusts = |address: &str| trusted.iter().any(|one| one.eq_ignore_ascii_case(address));
        // What is known belongs to the sender in the list. The window shows the
        // one in the whole message.
        let same = is_from(&message, &facts.from_name, &facts.from_address);
        let trusted = same && trusts(&facts.from_address);
        let pictures = pictures_in(&message);
        self.emit(Event::Opened(
            id,
            Box::new(Opened {
                account: facts.account,
                message,
                draft: facts.draft,
                known_sender: same && (known_sender || trusted),
                images_allowed: trusted,
            }),
        ));
        self.show_pictures(pictures).await?;
        Ok(None)
    }

    /// `None` if it is not on this computer. The error is a sentence.
    async fn read(
        &self,
        options: ParseOptions,
    ) -> Result<Option<Result<Message, String>>, SyncError> {
        let id = self.id;
        let turn = self.turn().await?;
        self.views
            .run(move |views| {
                let _turn = turn;
                let read = views.read_body(id, options)?;
                if let Some(Ok(message)) = &read {
                    let mut store = views.store();
                    // It failed before, perhaps with an older version.
                    if store.body_state(id)? != BodyState::Stored {
                        store.set_body(id, message)?;
                    }
                }
                Ok(read.map(|read| read.map_err(|error| error.to_string())))
            })
            .await
    }

    /// A process that started goes on after another message was opened. Going
    /// through the list quickly would start dozens at once.
    async fn turn(&self) -> Result<OwnedSemaphorePermit, SyncError> {
        let turn = self.readers.clone().acquire_owned().await;
        turn.map_err(|_| SyncError::Stopped)
    }

    /// Why the message is still not here after it was fetched.
    async fn why_not(&self) -> Result<String, SyncError> {
        let id = self.id;
        let state = self
            .views
            .run(move |views| Ok(views.store().body_state(id)?));
        Ok(match state.await? {
            BodyState::Problem(problem) => problem,
            _ => "This message is no longer on the server.".into(),
        })
    }

    /// Pictures inside the mail need no connection, so they are always shown.
    async fn show_pictures(&self, parts: Vec<u32>) -> Result<(), SyncError> {
        if parts.is_empty() {
            return Ok(());
        }
        let id = self.id;
        let raw = self
            .views
            .run(move |views| Ok(views.files.read(id)?))
            .await?;
        let Some(raw) = raw.map(Arc::new) else {
            return Ok(());
        };
        for part in parts {
            let raw = raw.clone();
            let turn = self.turn().await?;
            let picture = self.views.run(move |views| {
                let _turn = turn;
                let reader = &views.reader;
                let picture = reader.attachment(raw.to_vec(), part);
                // One that is damaged stays an empty frame.
                Ok(picture.and_then(|bytes| reader.image(bytes)).ok())
            });
            if let Some(picture) = picture.await? {
                self.emit(Event::Image(id, format!("part:{part}"), Arc::new(picture)));
            }
        }
        Ok(())
    }
}

fn is_from(message: &Message, name: &str, address: &str) -> bool {
    let from = message.headers.from.first();
    !address.is_empty()
        && from.is_some_and(|from| {
            from.label() == name && from.email.trim().to_lowercase() == address.to_lowercase()
        })
}

fn pictures_in(message: &Message) -> Vec<u32> {
    let mut parts = Vec::new();
    collect(&message.body, &mut parts);
    parts.truncate(MOST_PICTURES);
    parts
}

fn collect(blocks: &[Block], parts: &mut Vec<u32>) {
    for block in blocks {
        match block {
            Block::Image(ImageRef::Inline { part }) if !parts.contains(part) => parts.push(*part),
            Block::Quote(inner) => collect(inner, parts),
            Block::List { items, .. } => items.iter().for_each(|item| collect(item, parts)),
            Block::Table(rows) => rows.iter().flatten().for_each(|cell| collect(cell, parts)),
            _ => {}
        }
    }
}

/// The names under which these providers sign their findings about a mail. For
/// others nothing is trusted, because the sender could have written it.
fn trusted_authserv(host: &str) -> Vec<String> {
    let host = host.to_ascii_lowercase();
    let is_at = |name: &str| host == name || host.ends_with(&format!(".{name}"));
    let names: &[&str] = if is_at("gmail.com") {
        &["mx.google.com"]
    } else if is_at("mail.me.com") {
        &[
            "dmarc.icloud.com",
            "dkim-verifier.icloud.com",
            "spf.icloud.com",
        ]
    } else {
        &[]
    };
    names.iter().map(ToString::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_from_somebody_else_than_the_list_says_is_not_trusted() {
        let mail = b"From: Mia <MIA@example.com>\r\n\r\nHi";
        let message = barre_mime::parse(mail, &ParseOptions::default()).unwrap();
        assert!(is_from(&message, "Mia", "mia@example.com"));
        assert!(!is_from(&message, "Mia", "boss@example.com"));
        // The list keeps the start of a long name, and only that was checked.
        assert!(!is_from(&message, "Mi", "mia@example.com"));
        assert!(!is_from(&Message::default(), "", ""));
    }
}
