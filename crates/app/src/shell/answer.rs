//! Answering and forwarding the open mail. A draft that answers it already is
//! gone on with.

use std::rc::Rc;

use barre_core::protocol::{Account, Command, MessageId, Opened};
use gpui::{Context, Window};
use gpui_base::TextSelection;
use jiff::tz::TimeZone;

use super::Shell;
use crate::composer::{Kind, Me, Start, start};
use crate::list::long_date;
use crate::model::{Design, Model};

impl Shell {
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
        self.answer_with_selection(kind, marked, window, cx);
    }

    fn answer_with_selection(
        &mut self,
        kind: Kind,
        marked: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        let Some(id) = model.open else { return };
        let Some(opened) = model.opened.clone() else {
            self.answer_later = Some((id, kind));
            return;
        };
        let kind = if opened.draft { Kind::Edit } else { kind };
        // Without grouping the window does not know of drafts, so it asks.
        let drafts =
            !model.settings.conversations || model.conversation.iter().any(|row| row.draft);
        if matches!(kind, Kind::Reply | Kind::ReplyAll) && drafts {
            self.finding_draft = Some((id, kind, marked));
            self.model
                .update(cx, |model, _| model.send(Command::FindDraft(id)));
            return;
        }
        // Marked text is no quote of a draft that is continued.
        let marked = match kind {
            Kind::Edit => String::new(),
            _ => marked,
        };
        self.compose(kind, id, opened, marked, window, cx);
    }

    /// Goes on with the draft that answers `to`, or else starts the answer.
    pub(super) fn draft_found(
        &mut self,
        to: MessageId,
        found: Option<&(MessageId, Opened)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((_, kind, marked)) = self.finding_draft.take_if(|(id, _, _)| *id == to) else {
            return;
        };
        let model = self.model.read(cx);
        // The user went on to another mail meanwhile.
        let Some(opened) = model.opened.clone().filter(|_| model.open == Some(to)) else {
            return;
        };
        match found {
            Some((draft, found)) => {
                // The quote at its end stays folded, as it was.
                let quote = match model.design {
                    Design::None => {
                        let (me, date) = me_and_date(model, &opened);
                        start(Kind::Reply, to, &opened, &me, &date).draft.text
                    }
                    _ => String::new(),
                };
                let found = Rc::new(found.clone());
                self.compose(Kind::Edit, *draft, found, quote, window, cx);
                // Still below the mail that it answers.
                if let Some(writing) = &mut self.writing {
                    writing.below = true;
                }
            }
            None => self.compose(kind, to, opened, marked, window, cx),
        }
    }

    fn compose(
        &mut self,
        kind: Kind,
        id: MessageId,
        mut opened: Rc<Opened>,
        // What to quote alone, or for a draft the quote that may end it.
        marked: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        let (me, date) = me_and_date(model, &opened);
        let quote = match kind {
            Kind::Edit => marked.clone(),
            _ => String::new(),
        };
        let marked = Some(marked)
            .filter(|marked| !marked.is_empty() && matches!(kind, Kind::Reply | Kind::ReplyAll));
        // The user saw what they marked, even on a designed mail.
        let seen = marked.is_some();
        if let Some(marked) = marked {
            Rc::make_mut(&mut opened).message.text = marked;
        }
        let mut mail = start(kind, id, &opened, &me, &date);
        let original = match kind {
            Kind::Edit | Kind::Again => quote,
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
        let start = Start {
            mail,
            kept,
            original,
            unsaved: false,
            refused: false,
        };
        self.write(start, window, cx);
        if let Some(writing) = &mut self.writing {
            writing.below = matches!(kind, Kind::Reply | Kind::ReplyAll);
        }
    }
}

fn me_and_date(model: &Model, opened: &Opened) -> (Me, String) {
    let date = opened.message.headers.date.unwrap_or_default();
    let me = Me {
        account: model.addresses_of(opened.account),
        all: model.own_addresses(),
    };
    (me, long_date(date, &TimeZone::system()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::DemoState;
    use crate::reader::tests::{click, open_row};
    use crate::shell::tests::open;
    use gpui::TestAppContext;

    #[gpui::test]
    fn finding_no_saved_reply_preserves_the_selected_quote(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        shell.update_in(cx, |shell, window, cx| {
            shell
                .model
                .update(cx, |model, _| model.settings.conversations = false);
            shell.answer_with_selection(Kind::Reply, "tickets".into(), window, cx);
            assert!(shell.finding_draft.is_some());
        });
        cx.run_until_parked();
        click("original", cx);
        let text = shell.read_with(cx, |shell, cx| {
            shell.composer().unwrap().read(cx).shown_text(cx)
        });
        assert!(text.ends_with("> tickets"), "{text}");
        assert!(!text.contains("> The tickets"));
    }
}
