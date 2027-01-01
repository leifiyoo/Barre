//! Takes over what the user wrote: into the outbox or into the drafts.

use std::collections::VecDeque;

use barre_mime::{DraftFile, logo, mailbox, signed_html};

use super::changes::Undo;
use super::connect::Connect;
use super::letter::{PartKey, finish, named, people_of, store, take_along};
use super::run::Core;
use super::unsubscribe::TICKET as UNSUBSCRIBE;
use crate::protocol::{Account, Event, MessageId, Notice, Outgoing, Ticket};
use crate::sync::changes::now;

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

    fn forget(&mut self, ticket: Option<Ticket>) {
        self.0.retain(|one| Some(one.ticket) != ticket);
    }

    fn keep(&mut self, saved: Saved) {
        self.0.retain(|one| one.ticket != saved.ticket);
        self.0.push_back(saved);
        while self.0.len() > MOST_WRITING {
            self.0.pop_front();
        }
    }
}

impl<C: Connect> Core<C> {
    /// True if it is in the outbox.
    pub async fn send_mail(&mut self, ticket: Ticket, mail: Outgoing) -> bool {
        let saved = self.writing.of(mail.writing);
        let replaces = saved.and_then(|saved| saved.draft).or(mail.replaces);
        let known = saved.map(|saved| saved.parts.clone()).unwrap_or_default();
        // The mail that leaves a list was asked for and has nothing to correct.
        let delay = match ticket {
            UNSUBSCRIBE => 0,
            _ => i64::try_from(self.settings.undo_send.delay().as_secs()).unwrap_or(0),
        };
        let at = mail.at;
        if at.is_some_and(|at| at <= now()) {
            let reason = "Choose a time that is still to come.".into();
            self.emit(Event::Notice(Notice::NotSent { ticket, reason }));
            return false;
        }
        let due = match (at, delay) {
            (Some(at), _) => at,
            (None, 0) => 0,
            (None, delay) => now() + delay + GRACE,
        };
        let queued = self.views.run(move |views| {
            let accounts = views.store().accounts()?;
            let Some(account) = Account::owner(&accounts, &mail.draft.from.email) else {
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
                Ok(parts) => {
                    let files = parts.into_iter();
                    draft
                        .files
                        .extend(files.map(|(key, file)| named(key, file, &mail.renamed)));
                }
                Err(reason) => return Ok(Err(reason)),
            }
            let answers = draft.in_reply_to.clone();
            let from = match mailbox(&draft.from) {
                Ok(from) => from,
                Err(error) => return Ok(Err(error.to_string())),
            };
            let logo = account.logo.as_deref().and_then(logo);
            let width = logo.as_ref().map(|logo| logo.width_for(account.logo_width));
            if let Some(html) = signed_html(&draft.text, &account.signature, width) {
                draft.html = Some(html);
            }
            let picture = logo.as_ref().map(|logo| &logo.file);
            let finished = match finish(views, account, &draft, picture, people)? {
                Ok(finished) => finished,
                Err(reason) => return Ok(Err(reason)),
            };
            let id = store(views, finished)?;
            let mut store = views.store();
            store.queue_with(
                id,
                &from,
                due,
                replaces,
                answers.as_deref(),
                crate::store::SendOptions {
                    planned: at.is_some(),
                    remind: mail.remind,
                },
            )?;
            Ok(Ok(id))
        });
        let reason = match queued.await {
            Ok(Ok(id)) => {
                self.emit(Event::Notice(Notice::Sent(Some(ticket))));
                if delay > 0 || at.is_some() {
                    self.undo = Some(Undo::Send(id, ticket));
                    let what = if at.is_some() { "Scheduled" } else { "Sent" };
                    self.emit(Event::Undoable {
                        what: what.into(),
                        sent: Some(ticket),
                    });
                }
                self.wake_outboxes();
                self.refresh().await;
                return true;
            }
            Ok(Err(reason)) => reason,
            Err(error) => {
                crate::log::note(&crate::log::describe(&error));
                error.to_string()
            }
        };
        self.emit(Event::Notice(Notice::NotSent { ticket, reason }));
        false
    }

    pub async fn unschedule(&mut self, id: MessageId) {
        let done = self
            .views
            .run(move |views| Ok(views.store().unschedule(id, now() + UPLOAD_AFTER)?));
        match done.await {
            Ok(true) => {
                // There is no mail left that undo could stop.
                if matches!(self.undo, Some(Undo::Send(one, _)) if one == id) {
                    self.undo = None;
                }
                self.emit(Event::Notice(Notice::Unscheduled(id)));
                self.push();
                self.refresh().await;
            }
            Ok(false) => self.say("The mail is on its way already."),
            Err(error) => self.fail(&error),
        }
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

    /// Takes the draft away, also at the provider.
    pub async fn discard_draft(&mut self, writing: Option<Ticket>, replaces: Option<MessageId>) {
        let saved = self.writing.of(writing).and_then(|saved| saved.draft);
        self.writing.forget(writing);
        let Some(draft) = saved.or(replaces) else {
            return;
        };
        let done = self.write(move |views| Ok(views.store().drop_written(draft)?));
        if done.await {
            self.push();
            self.refresh().await;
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
            let sender = Account::owner(&accounts, &mail.draft.from.email);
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
            let files = parts.iter();
            draft
                .files
                .extend(files.map(|(key, file)| named(*key, file.clone(), &mail.renamed)));
            let finished = match finish(views, account, &draft, None, people)? {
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
        let reason = match stored.await {
            Ok(Ok((id, parts))) => {
                if let Some(ticket) = ticket {
                    self.writing.keep(Saved {
                        ticket,
                        draft: Some(id),
                        parts,
                    });
                    self.emit(Event::Notice(Notice::Saved(ticket)));
                }
                self.push();
                return self.refresh_soon();
            }
            Ok(Err(reason)) => reason,
            Err(error) => {
                crate::log::note(&crate::log::describe(&error));
                error.to_string()
            }
        };
        match ticket {
            Some(ticket) => self.emit(Event::Notice(Notice::NotSaved { ticket, reason })),
            None => self.say(format!("The draft was not saved. {reason}")),
        }
    }
}
