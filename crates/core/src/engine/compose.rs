//! Takes over what the user wrote: into the outbox or into the drafts.

use std::collections::VecDeque;

use barre_mime::{Address, Draft, DraftFile, Message, ParseOptions, build, mailbox};

use super::changes::Undo;
use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Account, AccountId, Event, MessageId, Notice, Outgoing, Ticket};
use crate::store::People;
use crate::sync::changes::now;
use crate::sync::{SyncError, Vault};

/// The mail stays a little longer than the button. A click in the last moment
/// still counts.
const GRACE: i64 = 2;
/// The composer saves every few seconds. The server gets a draft after this.
const UPLOAD_AFTER: i64 = 10;
/// Stands for the sender in a draft that has none. No account can have it.
const NOT_CHOSEN: &str = "nobody@sender.invalid";
/// Composers whose drafts are remembered. There is one at a time, and one more
/// that undo can bring back.
const MOST_WRITING: usize = 4;

type PartKey = (MessageId, u32);

/// What a composer saved so far.
#[derive(Default)]
struct Saved {
    ticket: Ticket,
    draft: Option<MessageId>,
    /// Attachments of stored messages. The draft that they come from is
    /// replaced by the first save.
    parts: Vec<(PartKey, DraftFile)>,
}

/// The drafts of the composers that are open, or were a moment ago.
#[derive(Default)]
pub(super) struct Writing(VecDeque<Saved>);

impl Writing {
    fn of(&self, ticket: Option<Ticket>) -> Option<&Saved> {
        self.0.iter().find(|one| Some(one.ticket) == ticket)
    }

    fn keep(&mut self, saved: Saved) {
        self.0.retain(|one| one.ticket != saved.ticket);
        self.0.push_back(saved);
        while self.0.len() > MOST_WRITING {
            self.0.pop_front();
        }
    }
}

/// A finished mail and where it belongs.
struct Finished {
    account: AccountId,
    raw: Vec<u8>,
    message: Message,
    people: People,
}

impl<C: Connect> Core<C> {
    pub async fn send_mail(&mut self, ticket: Ticket, mail: Outgoing) {
        let saved = self.writing.of(mail.writing);
        let replaces = saved.and_then(|saved| saved.draft).or(mail.replaces);
        let known = saved.map(|saved| saved.parts.clone()).unwrap_or_default();
        let delay = i64::try_from(self.settings.undo_send.delay().as_secs()).unwrap_or(0);
        let due = match delay {
            0 => 0,
            delay => now() + delay + GRACE,
        };
        let queued = self.views.run(move |views| {
            let accounts = views.store().accounts()?;
            let Some(account) = account_of(&accounts, &mail.draft.from) else {
                return Ok(Err("Choose the address to send from.".to_owned()));
            };
            let mut draft = mail.draft;
            let people = people_of(&draft);
            let everybody = people.to.iter().chain(&people.cc).chain(&people.bcc);
            if everybody.clone().next().is_none() {
                return Ok(Err("Add a recipient.".to_owned()));
            }
            // Blind copies are not in the mail, so `build` cannot check them.
            for one in everybody {
                if let Err(error) = mailbox(one) {
                    return Ok(Err(error.to_string()));
                }
            }
            match take_along(views, &mail.parts, &known)? {
                Ok(parts) => draft.files.extend(parts.into_iter().map(|(_, file)| file)),
                Err(reason) => return Ok(Err(reason)),
            }
            let answers = draft.in_reply_to.clone();
            let from = match mailbox(&draft.from) {
                Ok(from) => from,
                Err(error) => return Ok(Err(error.to_string())),
            };
            let finished = match finish(views, account, &draft, people)? {
                Ok(finished) => finished,
                Err(reason) => return Ok(Err(reason)),
            };
            let id = store(views, finished)?;
            let mut store = views.store();
            store.queue(id, &from, due, replaces, answers.as_deref())?;
            Ok(Ok(id))
        });
        let reason = match queued.await {
            Ok(Ok(id)) => {
                self.emit(Event::Notice(Notice::Sent(Some(ticket))));
                if delay > 0 {
                    self.undo = Some(Undo::Send(id));
                    self.emit(Event::Undoable {
                        what: "Sent".into(),
                        sent: Some(ticket),
                    });
                }
                self.wake_outboxes();
                return self.refresh().await;
            }
            Ok(Err(reason)) => reason,
            Err(error) => {
                crate::log::note(&crate::log::describe(&error));
                error.to_string()
            }
        };
        self.emit(Event::Notice(Notice::NotSent { ticket, reason }));
    }

    pub async fn send_again(&mut self, id: MessageId) {
        let again = self
            .views
            .run(move |views| Ok(views.store().send_again(id, 0)?));
        match again.await {
            Ok(true) => {
                // The window takes it off its list too. If it fails again at
                // once, that is news.
                self.failures.retain(|(failed, _)| *failed != id);
                self.emit(Event::Notice(Notice::Sent(None)));
                self.wake_outboxes();
                self.refresh().await;
            }
            Ok(false) => {}
            Err(error) => self.fail(&error),
        }
    }

    /// Each save makes a new message, and the one before goes. So there is a
    /// whole draft at any time.
    pub async fn save_draft(&mut self, mail: Outgoing) {
        let ticket = mail.writing;
        let saved = self.writing.of(ticket);
        let before = saved.and_then(|saved| saved.draft).or(mail.replaces);
        let known = saved.map(|saved| saved.parts.clone()).unwrap_or_default();
        let stored = self.views.run(move |views| {
            let accounts = views.store().accounts()?;
            let sender = account_of(&accounts, &mail.draft.from);
            let Some(account) = sender.or(accounts.first()) else {
                return Ok(Err("Add an account to keep drafts.".to_owned()));
            };
            let mut draft = mail.draft;
            // The user has to choose the address first. Until then no provider
            // gets the draft: it could be the wrong one.
            let due = sender.map(|_| now() + UPLOAD_AFTER);
            if mailbox(&draft.from).is_err() {
                draft.from.email = NOT_CHOSEN.into();
            }
            let people = people_of(&draft);
            for list in [&mut draft.to, &mut draft.cc] {
                list.retain(|one| mailbox(one).is_ok());
            }
            let parts = match take_along(views, &mail.parts, &known)? {
                Ok(parts) => parts,
                Err(reason) => return Ok(Err(reason)),
            };
            draft
                .files
                .extend(parts.iter().map(|(_, file)| file.clone()));
            let finished = match finish(views, account, &draft, people)? {
                Ok(finished) => finished,
                Err(reason) => return Ok(Err(reason)),
            };
            let id = store(views, finished)?;
            let mut store = views.store();
            store.place_draft(id, due)?;
            if let Some(before) = before {
                store.drop_written(before)?;
            }
            Ok(Ok((id, parts)))
        });
        match stored.await {
            Ok(Ok((id, parts))) => {
                if let Some(ticket) = ticket {
                    self.writing.keep(Saved {
                        ticket,
                        draft: Some(id),
                        parts,
                    });
                }
                self.push();
                self.refresh_soon();
            }
            Ok(Err(reason)) => self.say(format!("The draft was not saved. {reason}")),
            Err(error) => self.fail(&error),
        }
    }
}

fn account_of<'a>(accounts: &'a [Account], from: &Address) -> Option<&'a Account> {
    let same = |address: &String| address.eq_ignore_ascii_case(&from.email);
    accounts
        .iter()
        .find(|account| same(&account.address) || account.aliases.iter().any(same))
}

fn people_of(draft: &Draft) -> People {
    People {
        to: draft.to.clone(),
        cc: draft.cc.clone(),
        bcc: draft.bcc.clone(),
    }
}

/// The attachments of stored messages. The error is a sentence.
fn take_along(
    views: &Vault,
    parts: &[PartKey],
    known: &[(PartKey, DraftFile)],
) -> Result<Result<Vec<(PartKey, DraftFile)>, String>, SyncError> {
    const NOT_HERE: &str =
        "An attachment is not on this computer. Open the message it comes from and try again.";
    let mut files = Vec::new();
    let mut open: Option<(MessageId, Vec<u8>, Message)> = None;
    for key @ (id, part) in parts {
        if let Some(file) = known.iter().find(|(known, _)| known == key) {
            files.push(file.clone());
            continue;
        }
        if open.as_ref().is_none_or(|(open, ..)| open != id) {
            let Some(raw) = views.files.read(*id)? else {
                return Ok(Err(NOT_HERE.into()));
            };
            match views.reader.parse(raw.clone(), ParseOptions::default()) {
                Ok(message) => open = Some((*id, raw, message)),
                Err(error) => return Ok(Err(error.to_string())),
            }
        }
        let found = open.as_ref().and_then(|(_, raw, message)| {
            let mut all = message.attachments.iter();
            Some((raw, all.find(|one| one.part == *part)?))
        });
        let Some((raw, attachment)) = found else {
            return Ok(Err(NOT_HERE.into()));
        };
        match views.reader.attachment(raw.clone(), *part) {
            Ok(bytes) => files.push((
                *key,
                DraftFile {
                    name: attachment.name.clone(),
                    mime: attachment.mime.clone(),
                    bytes,
                },
            )),
            Err(error) => return Ok(Err(error.to_string())),
        }
    }
    Ok(Ok(files))
}

fn finish(
    views: &Vault,
    account: &Account,
    draft: &Draft,
    people: People,
) -> Result<Result<Finished, String>, SyncError> {
    let raw = match build(draft) {
        Ok(raw) => raw,
        Err(error) => return Ok(Err(error.to_string())),
    };
    Ok(
        match views.reader.parse(raw.clone(), ParseOptions::default()) {
            Ok(message) => Ok(Finished {
                account: account.id,
                raw,
                message,
                people,
            }),
            Err(error) => Err(error.to_string()),
        },
    )
}

/// The file comes first, so there is no mail without its text.
fn store(views: &Vault, mail: Finished) -> Result<MessageId, SyncError> {
    let headers = &mail.message.headers;
    let added =
        views
            .store()
            .add_written(mail.account, headers, mail.raw.len(), &mail.people, now());
    let id = added?;
    views.files.write(id, &mail.raw)?;
    views.store().set_body(id, &mail.message)?;
    Ok(id)
}
