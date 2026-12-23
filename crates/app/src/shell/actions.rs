use barre_core::protocol::{Command, Flag, MessageId, Row};
use gpui::{Context, Window};

use super::Shell;
use crate::keys;

impl Shell {
    pub(super) fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        self.list.update(cx, |list, cx| list.step(down, cx));
    }

    fn move_selection(
        &mut self,
        command: impl FnOnce(Vec<MessageId>) -> Command,
        cx: &mut Context<Self>,
    ) {
        self.model.update(cx, |model, cx| {
            model.move_selection(command);
            cx.notify();
        });
    }

    pub(super) fn on_archive(&mut self, _: &keys::Archive, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(Command::Archive, cx);
    }

    pub(super) fn on_delete(&mut self, _: &keys::Delete, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(Command::Delete, cx);
    }

    pub(super) fn on_spam(&mut self, _: &keys::Spam, _: &mut Window, cx: &mut Context<Self>) {
        self.move_selection(Command::Spam, cx);
    }

    pub(super) fn on_flag(&mut self, _: &keys::ToggleFlag, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle(Flag::Flagged, |row| row.flagged, cx);
    }

    pub(super) fn on_read(&mut self, _: &keys::ToggleRead, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle(Flag::Seen, |row| !row.unread, cx);
    }

    /// Sets a flag on all marked messages, or removes it if all have it.
    fn toggle(&mut self, flag: Flag, has: fn(&Row) -> bool, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let marked = |row: &&Row| model.selection.contains(row.id);
        let ids = model.selection.ids(&model.rows);
        if !ids.is_empty() {
            let on = !model.rows.iter().filter(marked).all(has);
            model.send(Command::Set { ids, flag, on });
        }
    }

    pub(super) fn on_undo(&mut self, _: &keys::Undo, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).undoable.is_some() {
            self.model.read(cx).send(Command::Undo);
            let start = self.undo_start.take();
            self.hide_undo(cx);
            if let Some(start) = start {
                self.write(*start, window, cx);
            }
        }
    }

    /// `Esc` closes what is on top: the search, then the message.
    pub(super) fn on_close(
        &mut self,
        _: &keys::Close,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if std::mem::take(&mut self.sidebar_over) {
            cx.notify();
            return;
        }
        if self.close_page(window, cx) {
            return;
        }
        if self.list.update(cx, |list, cx| list.end_search(window, cx)) {
            return;
        }
        self.model.update(cx, |model, cx| {
            model.close();
            cx.notify();
        });
        window.focus(&self.focus, cx);
    }
}
