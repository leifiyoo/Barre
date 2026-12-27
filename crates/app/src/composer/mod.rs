//! Writing a mail. Opens in place of the reader.

mod attach;
mod card;
mod doubt;
#[cfg(test)]
mod draft_tests;
mod fields;
mod file_name;
mod files;
mod help;
mod language;
mod later;
mod marks;
mod options;
mod original;
mod paste;
mod recipients;
mod remind;
mod save;
#[cfg(test)]
mod save_tests;
mod send;
mod snippets;
mod spelling;
mod start;
mod suggest;
#[cfg(test)]
pub mod tests;
mod thumbs;
mod typing;
#[cfg(test)]
mod undo_tests;
mod unsaved;
#[cfg(test)]
mod unsaved_tests;

use barre_core::mime::{Address, Attachment, Draft, DraftFile, to_html};
use barre_core::protocol::{Outgoing, Ticket};
use barre_i18n::{key, t};
use gpui::{
    AnyWindowHandle, AppContext, Context, Entity, EventEmitter, SharedString, Subscription, Task,
    Window,
};
use gpui_component::input::{InputEvent, InputState, TextareaState};

pub use recipients::{format_recipients, is_address, not_an_address, parse_recipients};
pub use start::{Kind, Me, answer_to, same, start};
pub use unsaved::Unsaved;

use crate::model::Model;

const CLOSED_TOO_EARLY: &str =
    key("You closed the mail before its files were attached. The draft does not have them.");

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
    /// The card is to fill the sheet.
    Grown,
    Closed,
}

/// What a composer starts with.
#[derive(Clone, Default)]
pub struct Start {
    pub mail: Outgoing,
    /// The attachments that `mail.parts` points to, to show them.
    pub kept: Vec<Attachment>,
    /// The end of the text, if Barre put the answered message there. It is not
    /// shown until the user asks. Never taken from a link or a stored draft.
    pub original: String,
    /// The drafts do not have all of it yet, though it was not changed since.
    pub unsaved: bool,
    /// Open again because it could not be saved. If the user closes it like that,
    /// it does not come back once more.
    pub refused: bool,
}

pub struct Composer {
    model: Entity<Model>,
    /// To ask a question from where no window is at hand.
    window: AnyWindowHandle,
    /// The user's own addresses.
    own: Vec<Address>,
    from: Address,
    to: Entity<InputState>,
    cc: Entity<InputState>,
    bcc: Entity<InputState>,
    subject: Entity<InputState>,
    text: Entity<TextareaState>,
    /// The text after the last change, to tell what was typed.
    last: SharedString,
    /// Shown as a card below the message that is answered.
    small: bool,
    /// Shows Cc and Bcc.
    copies: bool,
    /// The recipient being typed, to offer people for it.
    typing: Option<suggest::Typing>,
    /// The chosen one of the offered snippets. `None` while none are offered.
    snippet: Option<usize>,
    /// Attachments of stored messages.
    start: Start,
    files: Vec<DraftFile>,
    /// One for each of `files`, in their order.
    thumbs: Vec<thumbs::Thumb>,
    renaming: Option<file_name::Renaming>,
    /// One for each of the files that `start` kept.
    kept_pictures: Vec<Option<std::sync::Arc<gpui::RenderImage>>>,
    files_changed: bool,
    /// How many choices of files are still being read.
    reading: usize,
    reads: Option<Task<()>>,
    /// Pictures pasted so far, to number them.
    pasted: u32,
    /// The file dialog is open.
    choosing: Option<Task<()>>,
    /// What the fields held at first, to notice changes.
    before: Vec<SharedString>,
    error: Option<String>,
    phase: Phase,
    /// The AI is asked for a text.
    help: Option<help::Help>,
    /// Set while the user chooses when to send.
    plan: Option<later::Plan>,
    /// Saves that the engine has not answered yet.
    asked: u32,
    /// Waits for a pause in the writing.
    saving: Option<Task<()>>,
    /// Saves after a while also without a pause.
    overdue: Option<Task<()>>,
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
        subject.update(cx, |subject, cx| {
            subject.set_placeholder(t("Subject"), window, cx);
        });
        to.update(cx, |to, cx| {
            to.set_placeholder(t("Name or address"), window, cx);
        });
        let written = match original::split(&draft.text, &start.original) {
            Some(written) => written.to_owned(),
            None => {
                start.original.clear();
                start.mail.draft.text.clone()
            }
        };
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t("Write your mail"))
                .default_value(written)
        });
        spelling::check(&subject, &text, cx);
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
                cx.subscribe_in(&text, window, move |this, _, event, window, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.on_typed(window, cx);
                    }
                    on_input(this, event, cx);
                    this.on_snippet(event, cx);
                }),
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
            last: text.read(cx).value(),
            text,
            small: false,
            copies: !draft.cc.is_empty() || !draft.bcc.is_empty(),
            typing: None,
            snippet: None,
            files: draft.files.clone(),
            thumbs: Vec::new(),
            renaming: None,
            kept_pictures: thumbs::kept(&start.kept, model.read(cx)),
            files_changed: false,
            reading: 0,
            reads: None,
            choosing: None,
            pasted: 0,
            window: window.window_handle(),
            start,
            before: Vec::new(),
            error: None,
            phase: Phase::Writing,
            help: None,
            plan: None,
            asked: 0,
            saving: None,
            overdue: None,
            check: None,
            model,
        };
        composer.before = composer.values(cx);
        composer.show_marks(cx);
        composer.ask_thumbs(cx);
        // The window keeps a copy of every picture that it drew.
        cx.on_release(|this, cx| {
            let new = this.thumbs.iter().filter_map(|one| one.picture.clone());
            let all = this.kept_pictures.iter().flatten().cloned().chain(new);
            for picture in all.collect::<Vec<_>>() {
                cx.drop_image(picture, None);
            }
        })
        .detach();
        composer
    }

    fn values(&self, cx: &Context<Self>) -> Vec<SharedString> {
        let mut values: Vec<_> = [&self.to, &self.cc, &self.bcc, &self.subject]
            .iter()
            .map(|field| field.read(cx).value())
            .collect();
        values.push(self.whole_text(cx).into());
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
            error.get_or_insert_with(|| t("Add a recipient.").into());
        }
        if self.from.email.is_empty() {
            error = Some(t("Choose the address to send from.").into());
        }
        let old = &self.start.mail;
        let text = self.whole_text(cx);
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
            renamed: old.renamed.clone(),
            replaces: old.replaces,
            writing: old.writing,
            at: None,
            remind: old.remind,
        };
        (mail, error)
    }

    /// Closes. What was written goes to the drafts.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.close_help(cx);
        let let_go = self.start.refused && !self.touched(cx);
        self.save(cx);
        self.leave(let_go, cx);
        if self.phase == Phase::Writing && self.reading > 0 {
            self.model.update(cx, |model, cx| {
                model.error = Some(CLOSED_TOO_EARLY.into());
                cx.notify();
            });
        }
        cx.emit(ComposerEvent::Closed);
    }
}
