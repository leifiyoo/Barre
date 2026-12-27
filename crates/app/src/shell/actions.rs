use barre_core::protocol::{Command, Flag, MessageId, Row};
use barre_i18n::{t, tn};
use gpui::{App, Context, Entity, Window};
use gpui_component::WindowExt;
use gpui_component::button::ButtonVariant;

use super::Shell;
use super::pages::Page;
use crate::keys;
use crate::layout::{Panes, panes};
use crate::list::ListPane;
use crate::model::Model;
use crate::settings::Section;

/// More than this at once is worth a question.
pub(crate) const MANY: usize = 10;

impl Shell {
    pub(super) fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| list.step(down, cx));
    }

    /// Space scrolls the open mail. A focused button keeps it.
    pub(super) fn turn_page(&mut self, down: bool, window: &Window, cx: &mut Context<Self>) {
        let elsewhere = window.focused(cx).is_some_and(|focus| focus != self.focus);
        if elsewhere || self.model.read(cx).opened.is_none() {
            return cx.propagate();
        }
        self.reader
            .update(cx, |reader, cx| reader.turn_page(down, cx));
    }

    fn move_targets(
        &mut self,
        command: impl FnOnce(Vec<MessageId>) -> Command,
        cx: &mut Context<Self>,
    ) {
        self.model.update(cx, |model, cx| {
            model.move_targets(command);
            cx.notify();
        });
    }

    pub(super) fn on_archive(&mut self, _: &keys::Archive, _: &mut Window, cx: &mut Context<Self>) {
        self.move_targets(Command::Archive, cx);
    }

    /// Asks first where nothing can be taken back, and where many mails go at once.
    pub(super) fn on_delete(
        &mut self,
        _: &keys::Delete,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.read(cx);
        // What is marked now. Mail that arrives meanwhile is not meant.
        let ids = model.whole(&model.targets());
        let gone = !model.trashes_in_view().is_empty();
        if ids.is_empty() || (!gone && ids.len() <= MANY) {
            return self.move_targets(Command::Delete, cx);
        }
        ask_delete(
            &self.model,
            ids,
            gone,
            |model, ids| model.leave_with(ids, Command::Delete),
            window,
            cx,
        );
    }

    pub(super) fn on_snooze(
        &mut self,
        action: &keys::Snooze,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.model.update(cx, |model, cx| {
            if model.can_snooze() {
                model.snooze_targets(action.choice);
                cx.notify();
            }
        });
    }

    pub(super) fn on_unsnooze(
        &mut self,
        _: &keys::Unsnooze,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_targets(Command::Unsnooze, cx);
    }

    pub(super) fn on_mail_from(
        &mut self,
        action: &keys::MailFrom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Else the view would keep the message open over the list.
        self.model.update(cx, |model, cx| {
            model.close();
            cx.notify();
        });
        // A space or a quote would end the search word early.
        let breaks = |c: char| c.is_whitespace() || "\"“”„".contains(c);
        let words = format!("from:{}", action.address.replace(breaks, ""));
        self.list
            .update(cx, |list, cx| list.search_for(&words, window, cx));
    }

    pub(super) fn on_filter_from(
        &mut self,
        action: &keys::FilterFrom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.go_to_settings(Section::Mail, window, cx);
        if let Page::Settings(page, _) = &self.page {
            let address = action.address.clone();
            page.update(cx, |page, _| page.filter_from = Some(address));
        }
    }

    pub(super) fn on_spam(&mut self, _: &keys::Spam, _: &mut Window, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.spam_targets();
            cx.notify();
        });
    }

    pub(super) fn on_flag(&mut self, _: &keys::ToggleFlag, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle(Flag::Flagged, |row| row.flagged, cx);
    }

    pub(super) fn on_read(&mut self, _: &keys::ToggleRead, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle(Flag::Seen, |row| !row.unread, cx);
    }

    pub(super) fn on_unread_only(
        &mut self,
        _: &keys::UnreadOnly,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.model.update(cx, |model, cx| {
            model.set_unread_only(!model.unread_only);
            cx.notify();
        });
    }

    fn toggle(&mut self, flag: Flag, has: fn(&Row) -> bool, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.toggle(flag, has);
            cx.notify();
        });
    }

    pub(super) fn on_undo(&mut self, _: &keys::Undo, _: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).undoable.is_some() {
            self.model.read(cx).send(Command::Undo);
            // The mail can be on its way already, so the engine has to say yes.
            let start = self.undo_start.take();
            self.hide_undo(cx);
            self.undo_start = start;
        }
    }

    pub(super) fn on_refresh(&mut self, _: &keys::Refresh, _: &mut Window, cx: &mut Context<Self>) {
        self.list.update(cx, ListPane::refresh);
    }

    /// Marks rows only while the list is on screen. Nobody would see it otherwise,
    /// and the next key would act on all of them.
    pub(super) fn mark(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
        mark: impl FnOnce(&mut ListPane, &mut Context<ListPane>),
    ) {
        if panes(window, cx) != Panes::One || !self.reading(cx) {
            self.list.update(cx, mark);
        }
    }

    pub(super) fn on_find(&mut self, _: &keys::Find, window: &mut Window, cx: &mut Context<Self>) {
        // Not while a mail is written over the open one.
        if self.writing.is_none() || self.writes_below(window, cx) {
            self.reader
                .update(cx, |reader, cx| reader.start_find(window, cx));
        }
    }

    /// `Esc` closes what is on top: the search, then the message.
    pub(super) fn on_close(
        &mut self,
        _: &keys::Close,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Carried mails go back first.
        if cx.stop_active_drag(window) {
            cx.notify();
            return;
        }
        if std::mem::take(&mut self.folders_open) {
            cx.notify();
            return;
        }
        if self.close_page(window, cx) {
            return;
        }
        if self.reader.update(cx, |reader, cx| reader.end_find(cx)) {
            window.focus(&self.focus, cx);
            return;
        }
        if self.list.update(cx, |list, cx| list.end_search(window, cx)) {
            return;
        }
        self.left = self.model.read(cx).open.or(self.left);
        self.model.update(cx, |model, cx| {
            model.close();
            cx.notify();
        });
        window.focus(&self.focus, cx);
    }
}

/// Asks before `delete` runs. `gone`: the mails are in the trash, so nothing can
/// bring them back.
pub(crate) fn ask_delete(
    model: &Entity<Model>,
    ids: Vec<MessageId>,
    gone: bool,
    delete: fn(&mut Model, Vec<MessageId>),
    window: &mut Window,
    cx: &mut App,
) {
    let count = ids.len();
    let title = match (gone, count) {
        (true, 1) => t("Delete this mail for good?").to_owned(),
        (true, _) => tn(
            count,
            "Delete {n} mail for good?",
            "Delete {n} mails for good?",
        ),
        (false, _) => tn(
            count,
            "Move {n} mail to the trash?",
            "Move {n} mails to the trash?",
        ),
    };
    let (words, ok) = match gone {
        true => (
            t("Also deleted at your mail provider. There is no undo."),
            t("Delete"),
        ),
        false => (t("You can take them back from there."), t("Move to trash")),
    };
    let model = model.clone();
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let (model, ids) = (model.clone(), ids.clone());
        let dialog = dialog
            .confirm()
            .title(title.clone())
            .description(words)
            .ok_text(ok)
            .on_ok(move |_, _, cx| {
                model.update(cx, |model, cx| {
                    delete(model, ids.clone());
                    cx.notify();
                });
                true
            });
        match gone {
            true => dialog.ok_variant(ButtonVariant::Danger),
            false => dialog,
        }
    });
}
