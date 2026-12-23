//! Writing a mail. Opens in place of the reader.

mod attach;
mod fields;
mod files;
mod recipients;
mod start;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod undo_tests;

use std::time::Duration;

use barre_core::mime::{Address, Attachment, Draft, DraftFile};
use barre_core::protocol::{Command, Outgoing, Ticket};
use gpui::{AppContext, Context, Entity, EventEmitter, SharedString, Subscription, Task, Window};
use gpui_component::input::{InputEvent, InputState, TextareaState};

pub use recipients::{format_recipients, is_address, parse_recipients};
pub use start::{Kind, Me, start};

use crate::model::Model;

/// How long the check stays before the composer closes.
const CHECK_STAYS: Duration = Duration::from_millis(600);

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
}

pub struct Composer {
    model: Entity<Model>,
    /// The user's own addresses.
    own: Vec<Address>,
    from: Address,
    to: Entity<InputState>,
    cc: Entity<InputState>,
    bcc: Entity<InputState>,
    subject: Entity<InputState>,
    text: Entity<TextareaState>,
    /// Shows Cc and Bcc.
    copies: bool,
    /// Attachments of stored messages.
    start: Start,
    files: Vec<DraftFile>,
    /// What the fields held at first, to notice changes.
    before: Vec<SharedString>,
    error: Option<String>,
    phase: Phase,
    /// Reading files or showing the check. Dropped with the composer.
    task: Option<Task<()>>,
    _keys: [Subscription; 2],
}

impl EventEmitter<ComposerEvent> for Composer {}

impl Composer {
    pub fn new(
        model: Entity<Model>,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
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
        // The text field takes `Ctrl Enter` for itself, so it never gets to
        // the shortcut.
        let send = |this: &mut Self, event: &InputEvent, cx: &mut Context<Self>| {
            if matches!(
                event,
                InputEvent::PressEnter {
                    secondary: true,
                    ..
                }
            ) {
                this.send(cx);
            }
        };
        let own = model.read(cx).own_addresses();
        let mut composer = Self {
            _keys: [
                cx.subscribe(&text, move |this, _, event, cx| send(this, event, cx)),
                cx.subscribe(&subject, move |this, _, event, cx| send(this, event, cx)),
            ],
            // Empty if the account is gone. Then the user has to choose.
            from: match own.iter().any(|own| own.email == draft.from.email) {
                true => draft.from.clone(),
                false => Address::default(),
            },
            own,
            to,
            cc,
            bcc,
            subject,
            text,
            copies: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            files: draft.files.clone(),
            start,
            before: Vec::new(),
            error: None,
            phase: Phase::Writing,
            task: None,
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
        values.push(self.file_count().to_string().into());
        values
    }

    fn file_count(&self) -> usize {
        self.files.len() + self.start.kept.len()
    }

    /// Everything that was written, and the first thing that is wrong with it.
    fn collect(&self, cx: &Context<Self>) -> (Outgoing, Option<String>) {
        let mut error = None;
        let mut people = |field: &Entity<InputState>| -> Vec<Address> {
            let read = parse_recipients(&field.read(cx).value());
            read.into_iter()
                .filter_map(|one| one.map_err(|wrong| error.get_or_insert(wrong).len()).ok())
                .collect()
        };
        let (to, cc, bcc) = (people(&self.to), people(&self.cc), people(&self.bcc));
        if to.is_empty() && cc.is_empty() && bcc.is_empty() {
            error.get_or_insert_with(|| "Add a recipient.".into());
        }
        if self.from.email.is_empty() {
            error = Some("Choose the address to send from.".into());
        }
        let old = &self.start.mail;
        let draft = Draft {
            from: self.from.clone(),
            to,
            cc,
            bcc,
            subject: start::clean_subject(&self.subject.read(cx).value()),
            text: self.text.read(cx).value().to_string(),
            html: None,
            in_reply_to: old.draft.in_reply_to.clone(),
            references: old.draft.references.clone(),
            files: self.files.clone(),
        };
        let mail = Outgoing {
            draft,
            parts: old.parts.clone(),
            replaces: old.replaces,
        };
        (mail, error)
    }

    pub fn send(&mut self, cx: &mut Context<Self>) {
        if self.phase != Phase::Writing {
            return;
        }
        let (mail, error) = self.collect(cx);
        self.error = error;
        if self.error.is_none() {
            let ticket = self.model.update(cx, |model, _| model.next_ticket());
            self.phase = Phase::Sending(ticket);
            self.start.mail = mail.clone();
            cx.emit(ComposerEvent::Sending(ticket, Box::new(self.start.clone())));
            self.model.read(cx).send(Command::Send(ticket, mail));
        }
        cx.notify();
    }

    /// The engine took the mail. Shows the check for a moment.
    pub fn sent(&mut self, ticket: Ticket, cx: &mut Context<Self>) {
        if self.phase != Phase::Sending(ticket) {
            return;
        }
        self.phase = Phase::Sent;
        self.task = Some(cx.spawn(async move |this, cx| {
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
            cx.notify();
        }
        about_this
    }

    /// Closes. What was written goes to the drafts.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        // Once it is with the engine, a draft would be a second copy.
        if self.phase == Phase::Writing && self.values(cx) != self.before {
            let (mail, _) = self.collect(cx);
            self.model.read(cx).send(Command::SaveDraft(mail));
        }
        cx.emit(ComposerEvent::Closed);
    }
}
