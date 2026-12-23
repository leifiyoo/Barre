//! Writing a mail. Opens in place of the reader.

mod attach;
#[cfg(test)]
mod draft_tests;
mod fields;
mod files;
mod marks;
mod recipients;
mod save;
#[cfg(test)]
mod save_tests;
mod start;
#[cfg(test)]
mod suggest;
mod tests;
#[cfg(test)]
mod undo_tests;

use std::time::Duration;

use barre_core::mime::{Address, Attachment, Draft, DraftFile, to_html};
use barre_core::protocol::{Command, Outgoing, Ticket};
use gpui::{AppContext, Context, Entity, EventEmitter, SharedString, Subscription, Task, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};

pub use recipients::{format_recipients, is_address, not_an_address, parse_recipients};
pub use start::{Kind, Me, start};

use crate::model::Model;

/// How long the check stays before the composer closes.
const CHECK_STAYS: Duration = Duration::from_millis(600);

const CLOSED_TOO_EARLY: &str =
    "You closed the mail before its files were attached. The draft does not have them.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Writing,
    Sending(Ticket),
    Sent,
}

pub enum ComposerEvent {
    /// Handed to the engine, with a copy so that nothing is lost if the
    /// composer is gone before the answer comes.
    Sending(Ticket, Box<Start>),
    Closed,
}

/// What a composer starts with.
#[derive(Clone, Default)]
pub struct Start {
    pub mail: Outgoing,
    /// The attachments that `mail.parts` points to, to show them.
    pub kept: Vec<Attachment>,
    /// The drafts do not have all of it yet, though it was not changed since.
    pub unsaved: bool,
}

pub struct Composer {
    model: Entity<Model>,
    /// The user's own addresses.
    own: Vec<Address>,
    from: Address,
    to: Entity<InputState>,
    cc: Entity<InputState>,
    bcc: Entity<InputState>,
    /// The recipient being typed, to offer people for it.
    typing: Option<suggest::Typing>,
    subject: Entity<InputState>,
    text: Entity<TextareaState>,
    /// Shows Cc and Bcc.
    copies: bool,
    /// Attachments of stored messages.
    start: Start,
    files: Vec<DraftFile>,
    files_changed: bool,
    /// How many choices of files are still being read.
    reading: usize,
    reads: Option<Task<()>>,
    /// The file dialog is open.
    choosing: Option<Task<()>>,
    /// What the fields held at first, to notice changes.
    before: Vec<SharedString>,
    error: Option<String>,
    phase: Phase,
    /// Waits for a pause in the writing.
    saving: Option<Task<()>>,
    /// Shows the check for a moment.
    check: Option<Task<()>>,
    _fields: [Subscription; 5],
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Composer {
    pub fn new(
        model: Entity<Model>,
        mut start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // By this the engine knows which draft the next save replaces.
        if start.mail.writing.is_none() {
            start.mail.writing = Some(model.update(cx, |model, _| model.next_ticket()));
        }
        let draft = &start.mail.draft;
        let mut field =
            |value: String| cx.new(|cx| InputState::new(window, cx).default_value(value));
        let to = field(format_recipients(&draft.to));
        let cc = field(format_recipients(&draft.cc));
        let bcc = field(format_recipients(&draft.bcc));
        let subject = field(draft.subject.clone());
        let text = cx.new(|cx| TextareaState::new(window, cx).default_value(draft.text.clone()));
        if draft.to.is_empty() {
            to.update(cx, |to, cx| to.focus(window, cx));
        } else {
            text.update(cx, |text, cx| text.focus(window, cx));
        }
        let on_input = |this: &mut Self, event: &InputEvent, cx: &mut Context<Self>| match event {
            InputEvent::Change => this.save_soon(cx),
            // The fields take `Ctrl Enter` for themselves, so it never gets to
            // the shortcut.
            InputEvent::PressEnter {
                secondary: true, ..
            } => this.send(cx),
            _ => {}
        };
        let own = model.read(cx).own_addresses();
        let mut composer = Self {
            _fields: [
                cx.subscribe(&to, move |this, field, event, cx| {
                    on_input(this, event, cx);
                    this.on_people(&field, event, cx);
                }),
                cx.subscribe(&cc, move |this, field, event, cx| {
                    on_input(this, event, cx);
                    this.on_people(&field, event, cx);
                }),
                cx.subscribe(&bcc, move |this, field, event, cx| {
                    on_input(this, event, cx);
                    this.on_people(&field, event, cx);
                }),
                cx.subscribe(&subject, move |this, _, event, cx| {
                    on_input(this, event, cx)
                }),
                cx.subscribe(&text, move |this, _, event, cx| on_input(this, event, cx)),
            ],
            // Empty if the account is gone. Then the user has to choose.
            from: match own.iter().any(|own| own.email == draft.from.email) {
                true => draft.from.clone(),
                false => Address::default(),
            },
            own,
            to,
            cc,
            typing: None,
            bcc,
            subject,
            text,
            copies: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            files: draft.files.clone(),
            files_changed: false,
            reading: 0,
            reads: None,
            choosing: None,
            start,
            before: Vec::new(),
            error: None,
            phase: Phase::Writing,
            saving: None,
            check: None,
            model,
        };
        composer.before = composer.values(cx);
        composer
    }

    fn values(&self, cx: &Context<Self>) -> Vec<SharedString> {
        let mut values: Vec<_> = [&self.to, &self.cc, &self.bcc, &self.subject]
            .iter()
            .map(|field| field.read(cx).value())
            .collect();
        values.push(self.text.read(cx).value());
        values.push(self.from.email.clone().into());
        values
    }

    /// Everything that was written, and the first thing that is wrong with it.
    fn collect(&self, cx: &Context<Self>) -> (Outgoing, Option<String>) {
        let mut error = None;
        let mut people = |field: &Entity<InputState>| -> Vec<Address> {
            let read = parse_recipients(&field.read(cx).value());
            let read = read.into_iter().map(|one| {
                one.unwrap_or_else(|entry| {
                    error.get_or_insert_with(|| not_an_address(&entry));
                    // It cannot be sent like this, but a draft keeps it.
                    Address {
                        name: None,
                        email: entry,
                    }
                })
            });
            read.collect()
        };
        let (to, cc, bcc) = (people(&self.to), people(&self.cc), people(&self.bcc));
        if to.is_empty() && cc.is_empty() && bcc.is_empty() {
            error.get_or_insert_with(|| "Add a recipient.".into());
        }
        if self.from.email.is_empty() {
            error = Some("Choose the address to send from.".into());
        }
        let old = &self.start.mail;
        let text = self.text.read(cx).value().to_string();
        let draft = Draft {
            from: self.from.clone(),
            to,
            cc,
            bcc,
            subject: start::clean_subject(&self.subject.read(cx).value()),
            html: to_html(&text),
            text,
            in_reply_to: old.draft.in_reply_to.clone(),
            references: old.draft.references.clone(),
            files: self.files.clone(),
        };
        let mail = Outgoing {
            draft,
            parts: old.parts.clone(),
            replaces: old.replaces,
            writing: old.writing,
        };
        (mail, error)
    }

    pub fn send(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Writing {
            return;
        }
        let (mail, error) = self.collect(cx);
        self.error = match self.reading {
            0 => error,
            _ => Some("The files are still being attached. Send again in a moment.".into()),
        };
        if self.error.is_none() {
            let ticket = self.model.update(cx, |model, _| model.next_ticket());
            self.phase = Phase::Sending(ticket);
            // Undo opens it again, and closing it then has to keep it.
            self.start.unsaved = self.is_changed(cx);
            self.start.mail = mail.clone();
            cx.emit(ComposerEvent::Sending(ticket, Box::new(self.start.clone())));
            self.hand_over(Command::Send(ticket, mail), cx);
        }
        cx.notify();
    }

    /// The draft this mail replaces is about to go, so the reader lets go of
    /// it. Otherwise it could be continued with its old text.
    fn hand_over(&self, command: Command, cx: &mut Context<Self>) {
        let old = self.start.mail.replaces;
        self.model.update(cx, |model, cx| {
            model.send(command);
            if old.is_some() && model.open == old {
                model.close();
                cx.notify();
            }
        });
    }

    /// The engine took the mail. Shows the check for a moment.
    pub fn sent(&mut self, ticket: Ticket, cx: &mut Context<Self>) {
        if self.phase != Phase::Sending(ticket) {
            return;
        }
        self.phase = Phase::Sent;
        self.check = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHECK_STAYS).await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |_, cx| cx.emit(ComposerEvent::Closed));
        }));
        cx.notify();
    }

    /// The engine could not take the mail. Nothing written is lost.
    /// False if this was about another one.
    pub fn failed(&mut self, ticket: Ticket, reason: &str, cx: &mut Context<Self>) -> bool {
        let about_this = self.phase == Phase::Sending(ticket);
        if about_this {
            self.phase = Phase::Writing;
            self.error = Some(reason.to_owned());
            self.save_soon(cx);
            cx.notify();
        }
        about_this
    }

    /// Closes. What was written goes to the drafts.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        if self.phase == Phase::Writing && self.reading > 0 {
            self.model.update(cx, |model, cx| {
                model.error = Some(CLOSED_TOO_EARLY.into());
                cx.notify();
            });
        }
        cx.emit(ComposerEvent::Closed);
    }
}
