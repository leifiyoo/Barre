//! Puts mail into a folder from a menu, without dragging it there.

use barre_core::protocol::{Command, FolderId, Role, View};
use barre_i18n::t;
use gpui::{Context, Entity, Window};
use gpui_component::menu::PopupMenu;

use crate::list::one_line;
use crate::model::Model;
use crate::theme::IconName;
use crate::ui::{menu_icon, submenu_item};

impl Model {
    fn role_in_view(&self) -> Option<Role> {
        match self.view {
            View::Folder(id) => self.folder(id)?.role,
            _ => None,
        }
    }

    /// Whether the list is a spam folder, where "Spam" means the opposite.
    pub fn in_spam(&self) -> bool {
        self.role_in_view() == Some(Role::Spam)
    }

    /// Back into the inbox of the account whose spam folder is on screen.
    pub fn not_spam(&mut self) {
        let View::Folder(spam) = self.view else {
            return;
        };
        let mut accounts = self.folders.values();
        let account = accounts.find(|folders| folders.iter().any(|one| one.id == spam));
        let mut folders = account.into_iter().flatten();
        let inbox = folders.find(|one| one.role == Some(Role::Inbox));
        if let Some(inbox) = inbox.map(|one| one.id) {
            self.move_to(inbox);
        }
    }

    pub fn move_to(&mut self, to: FolderId) {
        self.move_targets(|ids| Command::Move { ids, to });
    }

    /// The folders that take all targets. None if these are of two accounts: a
    /// mail cannot go from one to the other.
    pub fn destinations(&self) -> Vec<(FolderId, String)> {
        let targets = self.targets();
        let mut accounts = targets.iter().filter_map(|id| self.row(*id));
        let Some(account) = accounts.next().map(|row| row.account) else {
            return Vec::new();
        };
        if accounts.any(|row| row.account != account) {
            return Vec::new();
        }
        let shown = match self.view {
            View::Folder(id) => Some(id),
            _ => None,
        };
        let folders = self.folders.get(&account).into_iter().flatten();
        folders
            .filter(|folder| Some(folder.id) != shown)
            // Trash and spam have lines of their own.
            .filter(|folder| matches!(folder.role, None | Some(Role::Inbox | Role::Archive)))
            .map(|folder| (folder.id, one_line(&folder.name)))
            .collect()
    }
}

/// Adds "Move to" with the folders of the account.
pub fn menu_items(
    menu: PopupMenu,
    model: &Entity<Model>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let folders = model.read(cx).destinations();
    if folders.is_empty() {
        return menu;
    }
    let model = model.clone();
    menu.submenu_with_icon(
        Some(menu_icon(IconName::Folder)),
        t("Move to"),
        window,
        cx,
        move |menu, _, _| {
            folders.iter().fold(menu, |menu, (id, name)| {
                let (model, id) = (model.clone(), *id);
                menu.item(submenu_item(name.clone()).on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| {
                        model.move_to(id);
                        cx.notify();
                    });
                }))
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::keys;
    use crate::shell::tests::open;

    #[gpui::test]
    fn mail_moves_to_a_folder_and_out_of_spam(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let first = model.read_with(cx, |model, _| model.rows[0].id);
        let folder = |role: Role, cx: &mut gpui::VisualTestContext| {
            model.read_with(cx, |model, _| {
                let account = model.row(first).unwrap().account;
                let all = &model.folders[&account];
                all.iter().find(|one| one.role == Some(role)).unwrap().id
            })
        };
        let (spam, inbox) = (folder(Role::Spam, cx), folder(Role::Inbox, cx));
        model.update(cx, |model, _| {
            model.open(first);
            assert!(model.destinations().iter().any(|(id, _)| *id != spam));
        });
        cx.dispatch_action(keys::Spam);
        model.update(cx, |model, _| model.show(View::Folder(spam)));
        cx.run_until_parked();
        model.update(cx, |model, _| {
            assert!(model.in_spam());
            model.open(first);
        });
        cx.run_until_parked();
        // "!" takes it out again.
        cx.dispatch_action(keys::Spam);
        cx.run_until_parked();
        model.read_with(cx, |model, _| {
            assert!(model.rows.iter().all(|row| row.id != first));
        });
        model.update(cx, |model, _| model.show(View::Folder(inbox)));
        cx.run_until_parked();
        model.read_with(cx, |model, _| {
            assert!(model.rows.iter().any(|row| row.id == first));
        });
    }

    #[gpui::test]
    fn all_mail_in_the_inboxes_can_be_marked_as_read(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        model.read_with(cx, |model, _| assert!(model.unread() > 0));
        model.update(cx, |model, _| {
            let folders = model.folders.values().flatten();
            let inboxes = folders.filter(|folder| folder.role == Some(Role::Inbox));
            model.send(Command::ReadAll(inboxes.map(|folder| folder.id).collect()));
        });
        cx.run_until_parked();
        model.read_with(cx, |model, _| {
            assert_eq!(model.unread(), 0);
            assert!(model.rows.iter().all(|row| !row.unread));
        });
    }
}
