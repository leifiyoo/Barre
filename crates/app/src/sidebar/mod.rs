//! The icons at the left edge, and all folders in a panel that opens from the
//! title of the list.

mod item;
mod manage;
#[cfg(test)]
mod manage_tests;
mod rail;

use barre_core::protocol::{Account, AccountId, AccountState, Role, View};
use barre_i18n::{t, tf};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Corners, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    ScrollHandle, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::spinner::Spinner;
use gpui_component::{Icon, Sizable, v_flex};

use crate::drag::Carried;
use crate::list::one_line;
use crate::model::Model;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{Fade, glide};
pub use item::folder_icon;
use item::{Entry, line};
pub use manage::{Emptied, ask_empty};
pub use rail::{SPACE, pill, place, rail};

const WIDTH: f32 = 240.0;
/// The corners of the panel.
pub const ROUND: f32 = 20.0;

/// The number behind a folder. Nobody reads the exact count of thousands.
pub fn unread_label(count: u32) -> Option<String> {
    match count {
        0 => None,
        1..=999 => Some(count.to_string()),
        _ => Some("999+".into()),
    }
}

/// All folders. Those of one account at a time, because they are the same again for each.
pub fn folders(
    model: &Entity<Model>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let shown = model.read(cx).shown_account();
    let unfolded = window.use_keyed_state("unfolded", cx, |_, _| shown);
    // Accounts that carried mails passed over stay open until they are let go.
    // Nothing above the pointer folds up, so no line runs away from it.
    let passed = window.use_keyed_state("passed", cx, |_, _| Vec::<AccountId>::new());
    if !model.read(cx).carrying(cx) && !passed.read(cx).is_empty() {
        passed.update(cx, |passed, _| passed.clear());
    }
    let scroll = window.use_keyed_state("folders-scroll", cx, |_, _| ScrollHandle::new());
    let scroll = scroll.read(cx).clone();
    let look = *cx.look();
    let list = v_flex()
        .id("folders")
        .role(gpui::Role::List)
        .aria_label(t("Folders"))
        .w(look.size(WIDTH))
        .p_1p5()
        .gap_0p5()
        .overflow_y_scroll()
        .track_scroll(&scroll);
    let data = model.read(cx);
    let draw = |entry: Entry| entry.draw(model, cx);
    let outbox = outbox(data).map(draw);
    let snoozed = draw(Entry::new(View::Snoozed, t("Reminders"), IconName::Clock));
    let new_folder = |id: AccountId| new_folder(model, id, cx);
    let list = match data.accounts.as_slice() {
        // The name of the only account would say nothing.
        [only] => list
            .child(snoozed)
            .children(outbox)
            .children(of_account(data, only).map(draw))
            .children(waiting(data, only.id, cx))
            .child(new_folder(only.id)),
        accounts => list
            .child(draw(
                Entry::new(View::AllInboxes, t("All inboxes"), IconName::Tray)
                    .unread(data.unread())
                    .with_menu(Some(manage::Offers::all_inboxes(data))),
            ))
            .child(snoozed)
            .children(outbox)
            .children(accounts.iter().flat_map(|account| {
                let open =
                    *unfolded.read(cx) == Some(account.id) || passed.read(cx).contains(&account.id);
                let name = name_of(account, data, open, &unfolded, cx);
                let name = unfolds_under(name, account.id, &passed).into_any_element();
                let folders = open
                    .then(|| of_account(data, account))
                    .into_iter()
                    .flatten();
                let rows = folders
                    .map(|entry| entry.draw(model, cx))
                    .chain(waiting(data, account.id, cx).filter(|_| open))
                    .chain(open.then(|| new_folder(account.id)));
                let folders = rows.enumerate().map(|(place, row)| {
                    let row = div().pl_4().child(row);
                    let id = ("unfolds", (account.id.0 as u64) << 16 | place as u64);
                    motion::in_turn(row, id, place).into_any_element()
                });
                std::iter::once(name).chain(folders).collect::<Vec<_>>()
            })),
    };
    v_flex()
        .relative()
        .min_h_0()
        .child(list.min_h_0())
        .child(glide("folders-glide", &scroll).fade(
            // Inside the line around the panel.
            Fade::into_color(look.pane()).corners(Corners::all(px(ROUND - 1.0))),
        ))
}

/// Folders that the server is still making.
fn waiting<'a>(
    data: &'a Model,
    account: AccountId,
    cx: &'a App,
) -> impl Iterator<Item = gpui::AnyElement> + 'a {
    let names = data.waiting_folders(account).enumerate();
    names.map(move |(number, name)| {
        let name = one_line(name);
        let id = ("making-folder", (account.0 as u64) << 16 | number as u64);
        line(id, IconName::Folder, name.clone().into(), cx)
            .debug_selector(move || format!("making-folder-{number}"))
            .role(gpui::Role::ListItem)
            .aria_label(tf("{name}, being created", &[("name", &name)]))
            .text_color(cx.look().ink_secondary)
            .child(Spinner::new().small())
            .into_any_element()
    })
}

/// Below the folders of an account.
fn new_folder(model: &Entity<Model>, account: AccountId, cx: &App) -> gpui::AnyElement {
    let model = model.clone();
    let id = ("new-folder", account.0 as u64);
    line(id, IconName::Plus, t("New folder").into(), cx)
        .debug_selector(move || format!("new-folder-{}", account.0))
        .role(gpui::Role::ListItem)
        .font_weight(FontWeight::MEDIUM)
        .on_click(move |_, window, cx| manage::ask_new(&model, account, window, cx))
        .into_any_element()
}

/// It is normally empty, and then it is only noise.
fn outbox(data: &Model) -> Option<Entry> {
    let waits = !data.failures.is_empty() || !data.scheduled.is_empty();
    let wanted = waits || data.view == View::Outbox;
    let failed = u32::try_from(data.failures.len()).unwrap_or(u32::MAX);
    wanted.then(|| Entry::new(View::Outbox, t("Outbox"), IconName::Clock).unread(failed))
}

fn of_account(data: &Model, account: &Account) -> impl Iterator<Item = Entry> {
    let folders = data.folders.get(&account.id).into_iter().flatten();
    folders.map(|folder| {
        // Unread mail in spam and trash is no reason to look.
        let unread = match folder.role {
            Some(Role::Spam | Role::Trash) => 0,
            _ => folder.unread,
        };
        let name = one_line(&folder.name);
        let entry = Entry::new(View::Folder(folder.id), &name, folder_icon(folder.role));
        entry.unread(unread).with_menu(manage::Offers::of(folder))
    })
}

/// Shows and hides the folders of an account.
fn name_of(
    account: &Account,
    data: &Model,
    open: bool,
    unfolded: &Entity<Option<AccountId>>,
    cx: &App,
) -> Stateful<Div> {
    let look = cx.look();
    let trouble = !matches!(account.state, AccountState::Ready | AccountState::FirstSync);
    let name = one_line(&account.name);
    let (id, unfolded) = (account.id, unfolded.clone());
    let folders = data.folders.get(&id).into_iter().flatten();
    let inbox = folders.filter(|folder| folder.role == Some(Role::Inbox));
    // Unfolded, the inbox says it itself.
    let count = match open {
        true => None,
        false => unread_label(inbox.map(|folder| folder.unread).sum()),
    };
    line(
        ("account", id.0 as u64),
        IconName::User,
        name.clone().into(),
        cx,
    )
    .debug_selector(move || format!("account-{}", id.0))
    .role(gpui::Role::ListItem)
    .aria_label(match trouble {
        true => tf("{name}, needs attention", &[("name", &name)]),
        false => name,
    })
    .aria_expanded(open)
    .when(trouble, |line| {
        line.child(
            Icon::new(IconName::Warning)
                .size(look.size(14.0))
                .flex_none()
                .text_color(look.negative),
        )
    })
    .children(count.map(|count| {
        div()
            .flex_none()
            .text_size(look.text_small())
            .text_color(look.ink_secondary)
            .child(count)
    }))
    .child(
        Icon::new(match open {
            true => IconName::CaretDown,
            false => IconName::CaretRight,
        })
        .size(look.size(12.0))
        .flex_none()
        .text_color(look.ink_secondary),
    )
    .on_click(move |_, _, cx| {
        unfolded.update(cx, |unfolded, cx| {
            *unfolded = (*unfolded != Some(id)).then_some(id);
            cx.notify();
        });
    })
}

/// The folders of an account show up under carried mails.
fn unfolds_under(
    line: Stateful<Div>,
    account: AccountId,
    passed: &Entity<Vec<AccountId>>,
) -> Stateful<Div> {
    let passed = passed.clone();
    line.on_drag_move::<Carried>(move |drag, _, cx| {
        if drag.bounds.contains(&drag.event.position) && !passed.read(cx).contains(&account) {
            passed.update(cx, |passed, cx| {
                passed.push(account);
                cx.notify();
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unread_counts_stay_short() {
        assert_eq!(unread_label(0), None);
        assert_eq!(unread_label(4).as_deref(), Some("4"));
        assert_eq!(unread_label(999).as_deref(), Some("999"));
        assert_eq!(unread_label(1000).as_deref(), Some("999+"));
    }
}
