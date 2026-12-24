//! Views and folders on the left.

mod item;

use barre_core::protocol::{Account, AccountState, Folder, Role, View};
use barre_core::update::Version;
use gpui::{
    App, Entity, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};
use gpui_component::v_flex;

use crate::keys;
use crate::layout::Panes;
use crate::list::one_line;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
pub use item::folder_icon;
use item::{Entry, line};

pub const WIDTH: f32 = 220.0;

/// With less room it only opens over the mail. With three panes the user decides.
pub fn is_shown(panes: Panes, hidden_by_user: bool) -> bool {
    panes == Panes::Three && !hidden_by_user
}

/// The number behind a folder. Nobody reads the exact count of thousands.
pub fn unread_label(count: u32) -> Option<String> {
    match count {
        0 => None,
        1..=999 => Some(count.to_string()),
        _ => Some("999+".into()),
    }
}

pub fn sidebar(model: &Entity<Model>, cx: &App) -> impl IntoElement + use<> {
    let look = *cx.look();
    let data = model.read(cx);
    let list = v_flex()
        .id("folders")
        .role(gpui::Role::List)
        .aria_label("Folders")
        .flex_1()
        .min_h_0()
        .p_2()
        .gap_0p5()
        .overflow_y_scroll();
    let list = match data.accounts.as_slice() {
        // The views would only say the same as its folders.
        [only] => list.children(alone(model, only, cx)),
        accounts => list
            .children(views(model, cx))
            .child(div().h_4().flex_none())
            .children(
                accounts
                    .iter()
                    .flat_map(|account| self::account(model, account, cx)),
            ),
    };
    v_flex()
        .w(look.size(WIDTH))
        .h_full()
        .flex_none()
        .child(list)
        .child(footer(data.update.version(), cx))
}

fn views(model: &Entity<Model>, cx: &App) -> Vec<gpui::AnyElement> {
    let data = model.read(cx);
    let mut views = vec![
        Entry::new(View::AllInboxes, "All inboxes", IconName::Tray).unread(data.unread()),
        Entry::new(View::Flagged, "Flagged", IconName::Flag),
        Entry::new(View::AllSent, "Sent", IconName::Sent),
    ];
    views.extend(outbox(data));
    views.into_iter().map(|one| one.draw(model, cx)).collect()
}

/// It is normally empty, and then it is only noise.
fn outbox(data: &Model) -> Option<Entry> {
    let wanted = !data.failures.is_empty() || data.view == View::Outbox;
    let failed = u32::try_from(data.failures.len()).unwrap_or(u32::MAX);
    wanted.then(|| Entry::new(View::Outbox, "Outbox", IconName::Clock).unread(failed))
}

/// The folders of the only account.
fn alone(model: &Entity<Model>, account: &Account, cx: &App) -> Vec<gpui::AnyElement> {
    let data = model.read(cx);
    let mut entries =
        vec![Entry::new(View::AllInboxes, "Inbox", IconName::Tray).unread(data.unread())];
    entries.push(Entry::new(View::Flagged, "Flagged", IconName::Flag));
    let folders = data.folders.get(&account.id).into_iter().flatten();
    let others = folders.filter(|folder| !matches!(folder.role, Some(Role::Inbox | Role::Flagged)));
    entries.extend(others.map(of_folder));
    entries.extend(outbox(data));
    entries.into_iter().map(|one| one.draw(model, cx)).collect()
}

/// One line, and below it the folders while one of them is shown.
fn account(model: &Entity<Model>, account: &Account, cx: &App) -> Vec<gpui::AnyElement> {
    let data = model.read(cx);
    let folders = data.folders.get(&account.id).map_or(&[][..], Vec::as_slice);
    let open = data.shown_account() == Some(account.id);
    let inbox = folders
        .iter()
        .find(|folder| folder.role == Some(Role::Inbox))
        .or(folders.first());
    let target = match (open, inbox) {
        (false, Some(inbox)) => View::Folder(inbox.id),
        _ => View::AllInboxes,
    };
    let warn = !matches!(account.state, AccountState::Ready | AccountState::FirstSync);
    let unread = inbox.map_or(0, |inbox| inbox.unread);
    let own = Entry::new(
        target,
        &one_line(&account.name),
        match open {
            true => IconName::CaretDown,
            false => IconName::CaretRight,
        },
    )
    .unread(if open { 0 } else { unread })
    .heads(account.id, open, warn);
    let mut lines = vec![own.draw(model, cx)];
    if open {
        lines.extend(
            folders
                .iter()
                .map(|it| of_folder(it).inside().draw(model, cx)),
        );
        lines.push(div().h_2().flex_none().into_any_element());
    }
    lines
}

fn of_folder(folder: &Folder) -> Entry {
    // Unread mail in spam and trash is no reason to look.
    let unread = match folder.role {
        Some(Role::Spam | Role::Trash) => 0,
        _ => folder.unread,
    };
    let name = one_line(&folder.name);
    Entry::new(View::Folder(folder.id), &name, folder_icon(folder.role)).unread(unread)
}

fn footer(update: Option<Version>, cx: &App) -> impl IntoElement + use<> {
    let button = |id: &'static str, icon, text: SharedString| {
        line(id, icon, text.clone(), cx)
            .role(gpui::Role::Button)
            .aria_label(text)
    };
    let update = update.map(|version| {
        let text = format!("Update to {version}").into();
        button("show-update", IconName::Download, text)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ShowUpdate), cx))
    });
    v_flex().flex_none().p_2().gap_0p5().children(update).child(
        button("open-settings", IconName::Settings, "Settings".into())
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::OpenSettings), cx)),
    )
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

    #[test]
    fn the_sidebar_goes_with_the_window_or_by_hand() {
        assert!(is_shown(Panes::Three, false));
        assert!(!is_shown(Panes::Three, true));
        assert!(!is_shown(Panes::Two, false));
        assert!(!is_shown(Panes::One, false));
    }
}
