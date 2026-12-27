//! Makes, renames and deletes folders, and empties the trash. What cannot be
//! taken back asks first.

use barre_i18n::{t, tf};
use std::rc::Rc;

use barre_core::protocol::{AccountId, Command, Folder, FolderChange, FolderId, Role};
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, ParentElement, Styled, Window, div,
};
use gpui_component::button::ButtonVariant;
use gpui_component::input::InputState;
use gpui_component::menu::PopupMenu;
use gpui_component::{WindowExt, v_flex};

use crate::list::one_line;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{field, menu_item, wide_button};

/// A name that nobody could read is a slip of the keyboard.
const LONGEST: usize = 100;

/// What a right click on a place offers.
#[derive(Clone)]
pub(super) struct Offers {
    /// What "Mark all as read" covers. Empty where it makes no sense.
    pub read: Vec<FolderId>,
    pub unread: u32,
    /// A folder that can be changed or emptied.
    pub folder: Option<(FolderId, Option<Role>)>,
}

impl Offers {
    pub fn of(folder: &Folder) -> Option<Self> {
        let read = matches!(
            folder.role,
            None | Some(Role::Inbox | Role::Archive | Role::Spam)
        );
        let change = matches!(folder.role, None | Some(Role::Trash | Role::Spam));
        (read || change).then(|| Self {
            read: read.then_some(folder.id).into_iter().collect(),
            unread: folder.unread,
            folder: change.then_some((folder.id, folder.role)),
        })
    }

    /// The inboxes of all accounts.
    pub fn all_inboxes(model: &Model) -> Self {
        let folders = model.folders.values().flatten();
        let inboxes = folders.filter(|folder| folder.role == Some(Role::Inbox));
        Self {
            read: inboxes.map(|folder| folder.id).collect(),
            unread: model.unread(),
            folder: None,
        }
    }
}

pub(super) fn folder_menu(
    model: Entity<Model>,
    offers: Offers,
    name: String,
) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu {
    move |mut menu, _, _| {
        let (model, name) = (model.clone(), name.clone());
        if !offers.read.is_empty() {
            let (model, read) = (model.clone(), offers.read.clone());
            menu = menu.item(
                menu_item(t("Mark all as read"), Some(IconName::Mail))
                    .disabled(offers.unread == 0)
                    .on_click(move |_, _, cx| {
                        model.read(cx).send(Command::ReadAll(read.clone()));
                    }),
            );
        }
        let Some((id, role)) = offers.folder else {
            return menu;
        };
        let empty = match role {
            Some(Role::Trash) => Some((t("Empty trash"), Emptied::Trash)),
            Some(Role::Spam) => Some((t("Empty spam"), Emptied::Spam)),
            _ => None,
        };
        if let Some((label, what)) = empty {
            return menu.item(
                menu_item(label, Some(IconName::Trash))
                    .on_click(move |_, window, cx| ask_empty(&model, vec![id], what, window, cx)),
            );
        }
        let (renaming, old) = (model.clone(), name.clone());
        menu.item(
            menu_item(t("Rename folder"), Some(IconName::Write))
                .on_click(move |_, window, cx| ask_rename(&renaming, id, &old, window, cx)),
        )
        .item(
            menu_item(t("Delete folder"), Some(IconName::Trash))
                .on_click(move |_, window, cx| ask_delete(&model, id, &name, window, cx)),
        )
    }
}

fn account_of(model: &Entity<Model>, id: FolderId, cx: &App) -> Option<AccountId> {
    let all = &model.read(cx).folders;
    let mut with = all
        .iter()
        .filter(|(_, folders)| folders.iter().any(|folder| folder.id == id));
    with.next().map(|(account, _)| *account)
}

pub(super) fn ask_new(
    model: &Entity<Model>,
    account: AccountId,
    window: &mut Window,
    cx: &mut App,
) {
    let model = model.clone();
    ask_name(
        t("New folder"),
        t("Create"),
        "",
        window,
        cx,
        move |name, cx| {
            model.update(cx, |model, cx| {
                model.make_folder(account, name);
                cx.notify();
            });
        },
    );
}

fn ask_rename(model: &Entity<Model>, id: FolderId, old: &str, window: &mut Window, cx: &mut App) {
    let Some(account) = account_of(model, id, cx) else {
        return;
    };
    // A folder in a folder is listed as "Outer / Inner". Only its own name changes.
    let old = old.rsplit(" / ").next().unwrap_or(old).to_owned();
    let (model, before) = (model.clone(), old.clone());
    ask_name(
        t("Rename folder"),
        t("Rename"),
        &old,
        window,
        cx,
        move |name, cx| {
            if name != before {
                let change = FolderChange::Rename(id, name);
                model.read(cx).send(Command::ChangeFolder(account, change));
            }
        },
    );
}

/// A form with one field, as large as the other forms of Barre. `done` gets the
/// name without spaces around it.
fn ask_name(
    title: &'static str,
    ok: &'static str,
    old: &str,
    window: &mut Window,
    cx: &mut App,
    done: impl Fn(String, &mut App) + 'static,
) {
    let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("Folder name")));
    input.update(cx, |input, cx| {
        input.set_value(old.to_owned(), window, cx);
        input.focus(window, cx);
    });
    let text = input.clone();
    // False if the name does not work, and then the dialog stays.
    let submit = Rc::new(move |cx: &mut App| {
        let name = text.read(cx).value().trim().to_owned();
        let fits = !name.is_empty()
            && name.chars().count() <= LONGEST
            && !name.chars().any(char::is_control);
        if fits {
            done(name, cx);
        }
        fits
    });
    window.open_dialog(cx, move |dialog, _, cx| {
        let look = cx.look();
        let (entered, clicked) = (submit.clone(), submit.clone());
        let button = wide_button("folder-name-ok", ok).on_click(move |_, window, cx| {
            if clicked(cx) {
                window.close_dialog(cx);
            }
        });
        dialog
            .title(crate::ui::title(title, look.size(20.0)))
            .w(look.size(400.0))
            .on_ok(move |_, _, cx| entered(cx))
            .child(
                v_flex()
                    .pt_2()
                    .gap_3()
                    .child(field(&input, t("Folder name"), cx))
                    .child(
                        div()
                            .debug_selector(|| "folder-name-ok".into())
                            .child(button),
                    ),
            )
    });
}

fn ask_delete(model: &Entity<Model>, id: FolderId, name: &str, window: &mut Window, cx: &mut App) {
    let Some(account) = account_of(model, id, cx) else {
        return;
    };
    let (model, title) = (
        model.clone(),
        tf("Delete the folder {name}?", &[("name", &one_line(name))]),
    );
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let model = model.clone();
        dialog
            .confirm()
            .title(title.clone())
            .description(t(
                "Also deleted at your mail provider, with the mail that is only in it. \
                 There is no undo.",
            ))
            .ok_text(t("Delete"))
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                let change = FolderChange::Delete(id);
                model.read(cx).send(Command::ChangeFolder(account, change));
                true
            })
    });
}

/// What "Empty" deletes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emptied {
    Trash,
    Spam,
}

impl Emptied {
    pub fn label(self) -> &'static str {
        match self {
            Self::Trash => t("Empty trash"),
            Self::Spam => t("Empty spam"),
        }
    }
}

pub fn ask_empty(
    model: &Entity<Model>,
    folders: Vec<FolderId>,
    what: Emptied,
    window: &mut Window,
    cx: &mut App,
) {
    let model = model.clone();
    let title = match what {
        Emptied::Trash => t("Empty the trash?"),
        Emptied::Spam => t("Empty the spam folder?"),
    };
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let (model, folders) = (model.clone(), folders.clone());
        dialog
            .confirm()
            .title(title)
            .description(t(
                "All mail in it is deleted for good, also at your mail provider. \
                 There is no undo.",
            ))
            .ok_text(what.label())
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                for folder in &folders {
                    model.read(cx).send(Command::EmptyTrash(*folder));
                }
                true
            })
    });
}
