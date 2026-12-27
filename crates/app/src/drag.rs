//! Mails are dragged from the list onto a folder and move there. While they are
//! carried, the folders open and each one says whether it takes them.

use barre_core::protocol::{Command, FolderId, MessageId, Role, View};
use barre_i18n::{t, tn};
use gpui::{
    App, AppContext, Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    Point, Render, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::list::one_line;
use crate::model::Model;
use crate::theme::ActiveLook;

#[cfg(test)]
mod tests;

/// The line of the list that the pointer took. If it is marked, all marked ones
/// come with it.
#[derive(Debug, Clone, Copy)]
pub struct Carried(MessageId);

/// Where the carried mails can be let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    /// The archive of the account of each mail.
    Archive,
    /// The trash of the account of each mail. What is there already stays.
    Trash,
    Folder(FolderId),
}

/// Follows the pointer and says what it carries.
pub struct Ghost {
    words: String,
    /// The pointer within the row, from where GPUI places this view.
    grip: Point<Pixels>,
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        div()
            .pl(self.grip.x + px(12.0))
            .pt(self.grip.y + px(8.0))
            .child(
                div()
                    .max_w(look.size(280.0))
                    .truncate()
                    .px_4()
                    .py_2()
                    .rounded_full()
                    // Dark on light, so that it is seen above anything.
                    .bg(look.ink)
                    .text_color(look.canvas)
                    .text_size(look.text())
                    .child(self.words.clone()),
            )
    }
}

/// Lets the pointer take a line of the list.
pub fn carry(
    row: Stateful<Div>,
    model: &Entity<Model>,
    line: MessageId,
    cx: &App,
) -> Stateful<Div> {
    if !model.read(cx).can_carry() {
        return row;
    }
    let model = model.clone();
    row.on_drag(Carried(line), move |carried, grip, _, cx| {
        let words = model.read(cx).carried_words(carried.0);
        let ghost = cx.new(|_| Ghost { words, grip });
        model.update(cx, |model, cx| {
            model.carried = ghost.downgrade();
            cx.notify();
        });
        ghost
    })
}

/// Makes a row of a folder take the carried mails. One that cannot steps back.
pub fn target(row: Stateful<Div>, model: &Entity<Model>, goal: Goal, cx: &App) -> Stateful<Div> {
    let data = model.read(cx);
    if !data.carrying(cx) {
        return row;
    }
    if !data.takes(goal) {
        return row.opacity(0.4);
    }
    let look = *cx.look();
    let model = model.clone();
    row.drag_over::<Carried>(move |row, _, _, _| row.bg(look.accent.opacity(0.3)))
        .on_drop(move |carried: &Carried, _, cx| {
            model.update(cx, |model, cx| {
                model.drop_on(carried.0, goal);
                cx.notify();
            });
        })
}

impl Model {
    /// Whether mails are on their way to a folder.
    pub fn carrying(&self, cx: &App) -> bool {
        cx.has_active_drag() && self.carried.upgrade().is_some()
    }

    /// Mail that is not sent yet stays where it is.
    fn can_carry(&self) -> bool {
        match self.view {
            View::Outbox | View::AllDrafts | View::Attachments => false,
            View::Folder(id) => self.role_of(id) != Some(Role::Drafts),
            _ => true,
        }
    }

    fn role_of(&self, folder: FolderId) -> Option<Role> {
        self.folder(folder).and_then(|folder| folder.role)
    }

    fn takes(&self, goal: Goal) -> bool {
        let shown = match self.view {
            View::Folder(id) => Some(id),
            _ => None,
        };
        let account = |folder| {
            let mut all = self.folders.iter();
            all.find(|(_, folders)| folders.iter().any(|one| one.id == folder))
                .map(|(account, _)| *account)
        };
        match goal {
            Goal::Archive => {
                self.view != View::AllArchived
                    && shown.and_then(|id| self.role_of(id)) != Some(Role::Archive)
            }
            Goal::Trash => {
                self.view != View::AllTrash
                    && shown.and_then(|id| self.role_of(id)) != Some(Role::Trash)
            }
            Goal::Folder(id) => {
                let fits = match self.role_of(id) {
                    Some(Role::Drafts | Role::Sent | Role::Flagged) => false,
                    Some(Role::Inbox) => self.view != View::AllInboxes,
                    Some(Role::Archive) => self.view != View::AllArchived,
                    Some(Role::Trash) => self.view != View::AllTrash,
                    _ => true,
                };
                // A mail cannot leave its account.
                fits && shown != Some(id) && shown.is_none_or(|from| account(from) == account(id))
            }
        }
    }

    /// The lines that go along with this one.
    fn carried_lines(&self, line: MessageId) -> Vec<MessageId> {
        match self.selection.contains(line) {
            true => self.selection.ids(&self.rows),
            false => vec![line],
        }
    }

    fn carried_words(&self, line: MessageId) -> String {
        let count = self.carried_lines(line).len();
        if count > 1 {
            return tn(count, "{n} mail", "{n} mails");
        }
        let subject = self.row(line).map(|row| row.subject.trim());
        match subject {
            Some(subject) if !subject.is_empty() => one_line(subject),
            _ => t("1 mail").into(),
        }
    }

    /// Moves the carried lines. What is marked and not carried stays marked.
    pub fn drop_on(&mut self, line: MessageId, goal: Goal) {
        if !self.takes(goal) {
            return;
        }
        let lines = self.carried_lines(line);
        let spam = matches!(goal, Goal::Folder(id) if self.role_of(id) == Some(Role::Spam));
        // Only one message of a conversation is spam, as with the key for it.
        let ids = match spam {
            true => self.single(&lines),
            false => self.whole(&lines),
        };
        let command = move |ids| match goal {
            Goal::Archive => Command::Archive(ids),
            // Not `Delete`, which removes what is in a trash already.
            Goal::Trash => Command::Trash(ids),
            Goal::Folder(to) => Command::Move { ids, to },
        };
        match self.selection.contains(line) {
            true => self.leave_with(ids, command),
            false => self.send(command(ids)),
        }
    }
}
