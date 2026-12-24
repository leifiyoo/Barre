//! The icons at the left edge, and all folders in a panel that opens from the
//! title of the list.

mod item;
mod rail;

use barre_core::protocol::{Account, AccountState, Role, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div,
};
use gpui_component::{Icon, h_flex, v_flex};

use crate::list::one_line;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use item::Entry;
pub use item::folder_icon;
pub use rail::{Place, SPACE, pill, place, rail};

const WIDTH: f32 = 256.0;

/// The number behind a folder. Nobody reads the exact count of thousands.
pub fn unread_label(count: u32) -> Option<String> {
    match count {
        0 => None,
        1..=999 => Some(count.to_string()),
        _ => Some("999+".into()),
    }
}

/// All folders of all accounts, one click away. What the rail has is not
/// repeated here.
pub fn folders(model: &Entity<Model>, cx: &App) -> impl IntoElement + use<> {
    let look = *cx.look();
    let data = model.read(cx);
    let list = v_flex()
        .id("folders")
        .role(gpui::Role::List)
        .aria_label("Folders")
        .w(look.size(WIDTH))
        .p_1p5()
        .gap_0p5()
        .overflow_y_scroll();
    let draw = |entry: Entry| entry.draw(model, cx);
    let outbox = outbox(data).map(draw);
    match data.accounts.as_slice() {
        // The name of the only account would say nothing.
        [only] => list
            .children(outbox)
            .children(of_account(data, only).map(draw)),
        accounts => list
            .child(draw(
                Entry::new(View::AllInboxes, "All inboxes", IconName::Tray).unread(data.unread()),
            ))
            .children(outbox)
            .children(accounts.iter().flat_map(|account| {
                let name = name_of(account, cx).into_any_element();
                std::iter::once(name).chain(of_account(data, account).map(draw))
            })),
    }
}

/// It is normally empty, and then it is only noise.
fn outbox(data: &Model) -> Option<Entry> {
    let wanted = !data.failures.is_empty() || data.view == View::Outbox;
    let failed = u32::try_from(data.failures.len()).unwrap_or(u32::MAX);
    wanted.then(|| Entry::new(View::Outbox, "Outbox", IconName::Clock).unread(failed))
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
        Entry::new(View::Folder(folder.id), &name, folder_icon(folder.role)).unread(unread)
    })
}

/// Stands above the folders of an account.
fn name_of(account: &Account, cx: &App) -> impl IntoElement + use<> {
    let look = cx.look();
    let trouble = !matches!(account.state, AccountState::Ready | AccountState::FirstSync);
    let name = one_line(&account.name);
    h_flex()
        .id(("account", account.id.0 as u64))
        .role(gpui::Role::Label)
        .aria_label(match trouble {
            true => format!("{name}, needs attention"),
            false => name.clone(),
        })
        .flex_none()
        .px_2()
        .pt_3()
        .pb_1()
        .gap_1p5()
        .text_size(look.text_small())
        .text_color(look.ink_secondary)
        .child(div().min_w_0().truncate().child(name))
        .when(trouble, |line| {
            line.child(
                Icon::new(IconName::Warning)
                    .size(look.size(14.0))
                    .flex_none()
                    .text_color(look.negative),
            )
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
