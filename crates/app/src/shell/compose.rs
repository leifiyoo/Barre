use std::rc::Rc;

use barre_core::protocol::{Account, Command, MessageId, Opened, Ticket};
use gpui::{AppContext, Context, Entity, Subscription, Window};
use gpui_base::TextSelection;
use jiff::tz::TimeZone;

use super::Shell;
use crate::composer::{Composer, ComposerEvent, Kind, Me, Start, start};
use crate::keys;
use crate::list::long_date;
use crate::model::Design;
use crate::theme::ActiveLook;

/// The composer while it is open.
pub struct Writing {
    pub composer: Entity<Composer>,
    /// The message that was open when writing began. Opening another one ends
    /// the writing.
    over: Option<MessageId>,
    /// An answer is written below its message, until the user wants more room.
    below: bool,
    _events: Subscription,
}

impl Shell {
    pub(super) fn write(&mut self, start: Start, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(writing) = self.writing.take() {
            writing
                .composer
                .update(cx, |composer, cx| composer.close(cx));
        }
        let model = self.model.clone();
        let composer = cx.new(|cx| Composer::new(model, start, window, cx));
        self.writing = Some(Writing {
            _events: cx.subscribe_in(&composer, window, |this, _, event, window, cx| {
                if let ComposerEvent::Sending(ticket, start) = event {
                    this.sending.push((*ticket, start.clone()));
                    return;
                }
                if let (ComposerEvent::Grown, Some(writing)) = (event, &mut this.writing) {
                    writing.below = false;
                    cx.notify();
                    return;
                }
                this.writing = None;
                window.focus(&this.focus, cx);
                cx.notify();
            }),
            composer,
            over: self.model.read(cx).open,
            below: false,
        });
        cx.notify();
    }

    /// An answer is written below its message.
    pub(super) fn write_below(&mut self) {
        if let Some(writing) = &mut self.writing {
            writing.below = true;
        }
    }

    /// The window closes, and with it the composer.
    pub(super) fn keep_writing(&mut self, cx: &mut Context<Self>) {
        if let Some(writing) = &self.writing {
            let composer = writing.composer.clone();
            composer.update(cx, |composer, cx| composer.save(cx));
        }
    }

    /// The engine took a mail. Keeps it for undo.
    pub(super) fn sent(&mut self, ticket: Ticket, cx: &mut Context<Self>) {
        self.undo_start = self.take_sending(ticket);
        if let Some(writing) = &self.writing {
            let composer = writing.composer.clone();
            composer.update(cx, |composer, cx| composer.sent(ticket, cx));
        }
    }

    /// The engine did not take a mail. The composer says why. If it is closed
    /// already, the mail goes to the drafts. A mail that Barre wrote by itself,
    /// such as to leave a list, has no composer at all.
    pub(super) fn not_sent(&mut self, ticket: Ticket, reason: &str, cx: &mut Context<Self>) {
        let Some((_, start)) = self.take_sending(ticket) else {
            self.model
                .update(cx, |model, _| model.error = Some(reason.to_owned()));
            self.start_error_timer(cx);
            return;
        };
        let composer = self.writing.as_ref().map(|open| open.composer.clone());
        let shown = composer.is_some_and(|composer| {
            composer.update(cx, |composer, cx| composer.failed(ticket, reason, cx))
        });
        if !shown {
            self.model.update(cx, |model, _| {
                let mut start = *start;
                let ticket = start.mail.writing.unwrap_or_else(|| model.next_ticket());
                start.mail.writing = Some(ticket);
                model.send(Command::SaveDraft(start.mail.clone()));
                model.unsaved.wait(1, start);
                model.error = Some(format!("{reason} The mail is in the drafts."));
            });
            self.start_error_timer(cx);
        }
    }

    /// Undo stopped a mail, so it is open again.
    pub(super) fn taken_back(
        &mut self,
        ticket: Ticket,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let stopped = self.undo_start.take_if(|(one, _)| *one == ticket);
        if let Some((_, start)) = stopped {
            self.write(*start, window, cx);
        }
    }

    /// A scheduled mail is a draft now. It opens again if it was to be changed.
    pub(super) fn unscheduled(
        &mut self,
        id: MessageId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edit = self.model.update(cx, |model, cx| {
            model.scheduled.remove(&id);
            let edit = model.editing.take() == Some(id) && model.open == Some(id);
            if !edit {
                model.news = Some("Not scheduled any more. The mail is in the drafts.".into());
                model.error = None;
            }
            cx.notify();
            edit
        });
        if edit {
            self.answer(Kind::Edit, window, cx);
        } else {
            self.start_error_timer(cx);
        }
    }

    /// The AI wrote a text, or did not.
    pub(super) fn helped(
        &self,
        ticket: Ticket,
        answer: &Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(open) = &self.writing {
            open.composer
                .update(cx, |composer, cx| composer.helped(ticket, answer, cx));
        }
        if let Some((pane, _)) = &self.voice {
            pane.update(cx, |pane, cx| pane.helped(ticket, answer, cx));
        }
    }

    /// The engine answered a save.
    pub(super) fn draft_answered(
        &mut self,
        ticket: Ticket,
        reason: Option<&str>,
        cx: &mut Context<Self>,
    ) {
        let open = self.writing.as_ref().map(|open| open.composer.clone());
        let known = open.is_some_and(|composer| {
            composer.update(cx, |composer, cx| composer.answered(ticket, reason, cx))
        });
        if !known {
            self.model.update(cx, |model, cx| {
                if let Some(sentence) = model.unsaved.answered(ticket, reason) {
                    model.error = Some(sentence);
                    cx.notify();
                }
            });
        }
    }

    /// Opens a mail again that could not be saved, once there is room for it.
    pub(super) fn bring_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.writing.is_some() || !self.shows_mail() {
            return;
        }
        let next = self.model.update(cx, |model, _| {
            let next = model.unsaved.next()?;
            // The composer says it.
            model.error = None;
            Some(next)
        });
        if let Some((start, reason)) = next {
            self.write(start, window, cx);
            if let Some(writing) = &self.writing {
                let composer = writing.composer.clone();
                composer.update(cx, |composer, cx| composer.explain(&reason, cx));
            }
        }
    }

    fn take_sending(&mut self, ticket: Ticket) -> Option<(Ticket, Box<Start>)> {
        let place = self.sending.iter().position(|(one, _)| *one == ticket)?;
        Some(self.sending.remove(place))
    }

    /// Opening a message while writing puts the mail into the drafts.
    pub(super) fn leave_composer(&mut self, cx: &mut Context<Self>) {
        let open = self.model.read(cx).open;
        if let Some(writing) = &self.writing
            && open.is_some()
            && open != writing.over
        {
            let composer = writing.composer.clone();
            composer.update(cx, |composer, cx| composer.close(cx));
        }
    }

    pub(super) fn on_write(
        &mut self,
        _: &keys::Write,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let new = self.empty_mail(cx);
        self.write(new, window, cx);
    }

    /// With the sender and the signature.
    pub(super) fn empty_mail(&self, cx: &Context<Self>) -> Start {
        let mut new = Start::default();
        let model = self.model.read(cx);
        if let Some(account) = model.writing_account() {
            new.mail.draft.from = account.as_sender();
            let signature = account.signature_text();
            if !signature.is_empty() {
                new.mail.draft.text = format!("\n\n{signature}");
            }
        }
        new
    }

    /// Runs an answer that had to wait for its message.
    pub(super) fn answer_waiting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let (open, arrived) = (model.open, model.opened.is_some());
        if let Some((id, kind)) = self
            .answer_later
            .take_if(|(id, _)| arrived || open != Some(*id))
            && open == Some(id)
        {
            self.answer(kind, window, cx);
        }
    }

    /// Starts a mail from the open message. A draft is always continued.
    pub(super) fn answer(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        // As in other mail apps, an answer to marked text quotes only that.
        let marked = TextSelection::selected_text(window, cx).trim().to_owned();
        let model = self.model.read(cx);
        let Some(id) = model.open else { return };
        let Some(mut opened) = model.opened.clone() else {
            self.answer_later = Some((id, kind));
            return;
        };
        let kind = if opened.draft { Kind::Edit } else { kind };
        let marked = Some(marked)
            .filter(|marked| !marked.is_empty() && matches!(kind, Kind::Reply | Kind::ReplyAll));
        // The user saw what they marked, even on a designed mail.
        let seen = marked.is_some();
        if let Some(marked) = marked {
            Rc::make_mut(&mut opened).message.text = marked;
        }
        let start = self.answer_start(kind, id, &opened, seen, cx);
        self.write(start, window, cx);
        if let Some(writing) = &mut self.writing {
            writing.below = matches!(kind, Kind::Reply | Kind::ReplyAll);
        }
    }

    /// The mail that answers, forwards or continues `opened`. `seen` says that the
    /// user marked the quoted text themselves.
    pub(super) fn answer_start(
        &self,
        kind: Kind,
        id: MessageId,
        opened: &Opened,
        seen: bool,
        cx: &Context<Self>,
    ) -> Start {
        let model = self.model.read(cx);
        let date = opened.message.headers.date.unwrap_or_default();
        let date = long_date(date, &TimeZone::system());
        let me = Me {
            account: model.addresses_of(opened.account),
            all: model.own_addresses(),
        };
        let mut mail = start(kind, id, opened, &me, &date);
        let original = match kind {
            Kind::Edit | Kind::Again => String::new(),
            // Its text can hold more than its picture shows. Nobody may send that
            // without seeing it.
            _ if !seen && !matches!(model.design, Design::None) => String::new(),
            _ => mail.draft.text.clone(),
        };
        let signature = model
            .account_of(&mail.draft.from.email)
            .map(Account::signature_text)
            // A copy has the signature of back then in its text.
            .filter(|signature| !signature.is_empty() && !matches!(kind, Kind::Edit | Kind::Again));
        if let Some(signature) = signature {
            mail.draft.text = format!("\n\n{signature}{}", mail.draft.text);
        }
        let kept = match mail.parts.is_empty() {
            true => Vec::new(),
            false => opened.message.attachments.clone(),
        };
        Start {
            mail,
            kept,
            original,
            unsaved: false,
            refused: false,
        }
    }

    /// Whether the message stays in sight above the answer. In a low window both
    /// would have too little room.
    pub(super) fn writes_below(&self, window: &Window, cx: &Context<Self>) -> bool {
        const LOWEST: f32 = 600.0;
        let high = window.viewport_size().height.as_f32() >= LOWEST * cx.look().scale().max(1.0);
        let model = self.model.read(cx);
        self.writing.as_ref().is_some_and(|writing| {
            high && writing.below && model.opened.is_some() && model.open == writing.over
        })
    }
}
