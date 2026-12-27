//! Opens a message: from this computer if it is there, else from the server.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_channel::Sender;
use barre_mime::{Block, ImageRef, Message, ParseOptions};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, oneshot, watch};

use super::connect::Connect;
use super::pages::{Canvas, Rest};
use super::pictures::{far_pictures, load_at_once};
use super::previews::previews_in;
use super::room::Room;
use super::run::Core;
use crate::log;
use crate::protocol::{AccountId, Event, MessageId, Notice, Opened, PageSize, Settings};
use crate::providers::trusted_authserv;
use crate::store::{BodyState, People};
use crate::sync::{Job, SyncError, Vault};

/// Each picture is read by a process of its own.
pub(super) const MOST_PICTURES: usize = 100;
/// Processes that read for the window at the same time.
pub(super) const MOST_READERS: usize = 3;
/// A mail that takes longer to show is noted in the log.
const SLOW: Duration = Duration::from_secs(2);
const NOT_HERE: &str =
    "This message is not on this computer yet, and the mail server cannot be reached.";

impl<C: Connect> Core<C> {
    pub fn open_message(&mut self, id: MessageId) {
        self.start_opening(id, None);
    }

    /// Shows a mail that is in no mailbox.
    pub fn open_mail_file(&mut self, path: PathBuf) {
        self.mail_files -= 1;
        self.start_opening(MessageId(self.mail_files), Some(path));
    }

    fn start_opening(&mut self, id: MessageId, file: Option<PathBuf>) {
        if let Some(before) = self.opening.take() {
            before.abort();
        }
        self.paging.abort_all();
        self.open = Some(id);
        self.room = Arc::new(Room::new());
        self.canvas = Arc::default();
        // A click that came too late must not count for the next message.
        self.wanted = watch::Sender::new(false);
        let opening = Opening {
            id,
            file,
            connect: self.connect.clone(),
            wanted: self.wanted.clone(),
            page_size: self.page_size.subscribe(),
            fetchers: self.fetchers.clone(),
            views: self.views.clone(),
            jobs: self
                .running
                .iter()
                .map(|(id, one)| (*id, one.jobs.clone()))
                .collect(),
            settings: self.settings.clone(),
            events: self.events.clone(),
            readers: self.readers.clone(),
            room: self.room.clone(),
            canvas: self.canvas.clone(),
        };
        self.opening = Some(tokio::spawn(Arc::new(opening).run()));
    }
}

pub(super) struct Opening<C> {
    pub id: MessageId,
    pub file: Option<PathBuf>,
    pub connect: C,
    /// Whether the pictures on servers may come.
    pub wanted: watch::Sender<bool>,
    pub page_size: watch::Receiver<PageSize>,
    pub fetchers: Arc<Semaphore>,
    pub views: Arc<Vault>,
    jobs: HashMap<AccountId, Sender<Job>>,
    pub settings: Settings,
    events: Sender<Event>,
    pub readers: Arc<Semaphore>,
    pub room: Arc<Room>,
    /// The page of a designed mail, for the printer.
    pub canvas: Arc<Mutex<Option<Arc<Canvas>>>>,
}

impl<C: Connect> Opening<C> {
    async fn run(self: Arc<Self>) {
        let opened = match &self.file {
            Some(path) => self.open_file(path.clone()).await,
            None => self.open().await,
        };
        let rest = match opened {
            Ok(Ok(rest)) => rest,
            Ok(Err(sentence)) => return self.not_opened(sentence),
            Err(error) => {
                log::note(&log::describe(&error));
                return self.not_opened(error.to_string());
            }
        };
        // The text is on screen. What fails now is about the rest of it.
        if let Err(error) = self.show_rest(rest).await {
            log::note(&log::describe(&error));
            self.emit(Event::Notice(Notice::Error(error.to_string())));
        }
    }

    fn not_opened(&self, reason: String) {
        // A mail from a file has no place in the window before it is open.
        let notice = match self.file {
            Some(_) => Notice::Error(reason),
            None => Notice::NotOpened {
                id: self.id,
                reason,
            },
        };
        self.emit(Event::Notice(notice));
    }

    pub(super) fn emit(&self, event: Event) {
        // Fails only when the window is gone, and then nobody is listening.
        let _ = self.events.try_send(event);
    }

    /// Shows the text. The error is a sentence for the user if that is not possible.
    async fn open(&self) -> Result<Result<Rest, String>, SyncError> {
        let (id, asked_at) = (self.id, Instant::now());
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
            return Ok(Err("This message is no longer on the server.".into()));
        };
        let options = ParseOptions {
            trusted_authserv: servers
                .iter()
                .flat_map(|servers| trusted_authserv(&servers.imap.host))
                .map(ToString::to_string)
                .collect(),
            strip_tracking: self.settings.strip_tracking,
        };
        let checked = !options.trusted_authserv.is_empty();
        let mut read = self.read(options.clone()).await?;
        let mut server = Duration::ZERO;
        if read.is_none() {
            let from_server = Instant::now();
            let (done, answer) = oneshot::channel();
            let asked = self.jobs.get(&facts.account);
            let asked = asked.is_some_and(|jobs| jobs.try_send(Job::Fetch(id, done)).is_ok());
            if !asked || answer.await.is_err() {
                return Ok(Err(NOT_HERE.into()));
            }
            server = from_server.elapsed();
            read = self.read(options).await?;
        }
        let mut message = match read {
            Some(Ok(message)) => message,
            Some(Err(sentence)) => return Ok(Err(sentence)),
            None => return self.why_not().await.map(Err),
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
        let rest = Rest::of(&mut message);
        let at_once = load_at_once(&self.settings, &message, &facts, trusted, checked);
        if at_once {
            self.wanted.send_replace(true);
        }
        if let Some(note) = slow(asked_at.elapsed(), server) {
            log::note(&note);
        }
        self.emit(Event::Opened(
            id,
            Box::new(Opened {
                account: facts.account,
                message,
                designed: rest.page.is_some(),
                draft: facts.draft,
                known_sender: same && (known_sender || trusted),
                images_allowed: at_once,
            }),
        ));
        Ok(Ok(rest))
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
    pub(super) async fn turn(&self) -> Result<OwnedSemaphorePermit, SyncError> {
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
    pub(super) async fn show_pictures(
        &self,
        parts: Vec<u32>,
        page: Option<&Arc<Canvas>>,
    ) -> Result<(), SyncError> {
        if parts.is_empty() {
            return Ok(());
        }
        let id = self.id;
        let raw = self.views.run(move |views| Ok(views.raw(id)?)).await?;
        let Some(raw) = raw.map(Arc::new) else {
            return Ok(());
        };
        for part in parts {
            let raw = raw.clone();
            let turn = self.turn().await?;
            let picture = self.views.run(move |views| {
                let _turn = turn;
                let reader = &views.reader;
                let file = reader.attachment(raw.to_vec(), part);
                // One that is damaged stays an empty frame.
                let picture = file.and_then(|file| Ok((reader.image(file.clone())?, file)));
                Ok(picture.ok())
            });
            if let Some((picture, file)) = picture.await? {
                let name = format!("part:{part}");
                if let Some(page) = page {
                    page.add(name.clone(), file);
                }
                if self.room.take(&picture) {
                    self.emit(Event::Image(id, name, Arc::new(picture)));
                }
            }
        }
        Ok(())
    }
}

/// Says where the time went, and nothing about the mail.
fn slow(all: Duration, server: Duration) -> Option<String> {
    (all >= SLOW).then(|| {
        let (all, server) = (all.as_secs_f32(), server.as_secs_f32());
        format!("a mail took {all:.1} s to open, {server:.1} s of it for the server")
    })
}

fn is_from(message: &Message, name: &str, address: &str) -> bool {
    let from = message.headers.from.first();
    !address.is_empty()
        && from.is_some_and(|from| {
            from.label() == name && from.email.trim().to_lowercase() == address.to_lowercase()
        })
}

impl Rest {
    /// Takes the page out of the message: the window has no use for it.
    pub fn of(message: &mut Message) -> Self {
        let own = pictures_in(message);
        Self {
            page: message.page.take(),
            files: previews_in(message, &own),
            own,
            far: far_pictures(message),
        }
    }
}

fn pictures_in(message: &Message) -> Vec<u32> {
    let mut parts = Vec::new();
    visit(&message.body, &mut |block| {
        if let Block::Image(ImageRef::Inline { part }) = block
            && !parts.contains(part)
            && parts.len() < MOST_PICTURES
        {
            parts.push(*part);
        }
    });
    parts
}

/// Every block, at any depth.
pub(super) fn visit(blocks: &[Block], take: &mut impl FnMut(&Block)) {
    for block in blocks {
        take(block);
        match block {
            Block::Quote(inner) => visit(inner, take),
            Block::List { items, .. } => items.iter().for_each(|item| visit(item, take)),
            Block::Table(rows) => rows.iter().flatten().for_each(|cell| visit(cell, take)),
            _ => {}
        }
    }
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

    #[test]
    fn only_a_slow_open_is_noted() {
        let ms = Duration::from_millis;
        assert_eq!(slow(ms(1999), ms(0)), None);
        assert_eq!(
            slow(ms(31_000), ms(30_400)).unwrap(),
            "a mail took 31.0 s to open, 30.4 s of it for the server"
        );
    }
}
