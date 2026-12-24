//! Views and folders on the left.

mod item;

use barre_core::protocol::{AccountState, Role, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, Entity, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::sidebar::{Sidebar, SidebarGroup, SidebarMenu};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use crate::keys;
use crate::layout::Panes;
use crate::list::one_line;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button};
use crate::updates::Update;
pub use item::folder_icon;
use item::{Section, entry};

pub const WIDTH: f32 = 220.0;

/// Below three panes the sidebar is always a rail of icons. With three the user
/// decides.
pub fn is_collapsed(panes: Panes, hidden_by_user: bool) -> bool {
    panes != Panes::Three || hidden_by_user
}

/// The number behind a folder. Nobody reads the exact count of thousands.
pub fn unread_label(count: u32) -> Option<String> {
    match count {
        0 => None,
        1..=999 => Some(count.to_string()),
        _ => Some("999+".into()),
    }
}

pub fn sidebar(
    model: &Entity<Model>,
    collapsed: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    Sidebar::new("sidebar")
        .collapsed(collapsed)
        .w(cx.look().size(WIDTH))
        .header(header(collapsed, window, cx))
        .children(sections(model, cx))
        .footer(footer(&model.read(cx).update, collapsed, cx))
}

fn header(collapsed: bool, _: &mut Window, cx: &mut App) -> impl IntoElement {
    let look = *cx.look();
    let toggle = icon_button("toggle-sidebar", IconName::Sidebar, "Sidebar")
        .small()
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ToggleSidebar), cx));
    let mark = Icon::new(IconName::Mark)
        .size(look.size(22.0))
        .text_color(look.ink);
    let search = by_keyboard(h_flex().id("search-everything"), &look)
        .role(gpui::Role::Button)
        .aria_label("Search everything")
        .h(look.size(28.0))
        .w_full()
        .px_2()
        .gap_2()
        .rounded(px(8.0))
        .text_size(look.text())
        .text_color(look.ink_secondary)
        .hover(|row| row.bg(look.hover()))
        .when(collapsed, |row| row.justify_center())
        .child(Icon::new(IconName::Search).size(look.size(16.0)))
        .when(!collapsed, |row| {
            row.child(div().flex_1().child("Search"))
                .child(div().text_size(look.size(12.0)).child("Ctrl K"))
        })
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::SearchAll), cx));
    let top = if collapsed {
        v_flex().gap_2().items_center().child(mark).child(toggle)
    } else {
        h_flex().justify_between().pl_2().child(mark).child(toggle)
    };
    v_flex().w_full().gap_3().child(top).child(search)
}

fn footer(update: &Update, collapsed: bool, cx: &App) -> impl IntoElement {
    let settings = footer_row(
        "open-settings",
        IconName::Settings,
        "Settings",
        collapsed,
        cx,
    )
    .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::OpenSettings), cx));
    let update = update.version().map(|version| {
        let text = format!("Update to {version}");
        footer_row("show-update", IconName::Download, text, collapsed, cx)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ShowUpdate), cx))
    });
    v_flex().w_full().pt_2().children(update).child(settings)
}

fn footer_row(
    id: &'static str,
    icon: IconName,
    text: impl Into<SharedString>,
    collapsed: bool,
    cx: &App,
) -> Stateful<Div> {
    let look = *cx.look();
    let text = text.into();
    by_keyboard(h_flex().id(id), &look)
        .role(gpui::Role::Button)
        .aria_label(text.clone())
        .h(look.size(28.0))
        .w_full()
        .px_2()
        .gap_2()
        .rounded(px(8.0))
        .text_size(look.text())
        .hover(|row| row.bg(look.hover()))
        .when(collapsed, |row| row.justify_center())
        .child(Icon::new(icon).size(look.size(16.0)))
        .when(!collapsed, |row| row.child(text))
}

fn sections(model: &Entity<Model>, cx: &App) -> Vec<Section> {
    let data = model.read(cx);
    let mut top = SidebarMenu::new()
        .gap_0p5()
        .child(entry(
            model,
            View::AllInboxes,
            "All inboxes",
            IconName::Tray,
            IconName::TrayFill,
            data.unread(),
            cx,
        ))
        .child(entry(
            model,
            View::Flagged,
            "Flagged",
            IconName::Flag,
            IconName::FlagFill,
            0,
            cx,
        ))
        .child(entry(
            model,
            View::AllSent,
            "Sent",
            IconName::Sent,
            IconName::SentFill,
            0,
            cx,
        ));
    // The outbox is normally empty, and then it is only noise.
    if !data.failures.is_empty() || data.view == View::Outbox {
        let failed = data.failures.len() as u32;
        top = top.child(entry(
            model,
            View::Outbox,
            "Outbox",
            IconName::Clock,
            IconName::ClockFill,
            failed,
            cx,
        ));
    }
    let mut sections = vec![Section::Top(Box::new(top))];
    for account in &data.accounts {
        let folders = data.folders.get(&account.id).into_iter().flatten();
        let items = folders.map(|folder| {
            let (icon, filled) = folder_icon(folder.role);
            // Unread mail in spam and trash is no reason to look.
            let unread = match folder.role {
                Some(Role::Spam | Role::Trash) => 0,
                _ => folder.unread,
            };
            entry(
                model,
                View::Folder(folder.id),
                &one_line(&folder.name),
                icon,
                filled,
                unread,
                cx,
            )
        });
        let look = *cx.look();
        let warn = !matches!(account.state, AccountState::Ready | AccountState::FirstSync);
        let group = SidebarGroup::new(account.name.clone())
            .suffix(move |_, _| {
                div().when(warn, |place| {
                    place.child(
                        Icon::new(IconName::Warning)
                            .size(look.size(14.0))
                            .text_color(look.negative),
                    )
                })
            })
            .child(SidebarMenu::new().gap_0p5().children(items));
        sections.push(Section::Account(group));
    }
    sections
}

/// Clicking an entry shows its view.
fn show(model: &Entity<Model>, view: View, cx: &mut App) {
    model.update(cx, |model, cx| {
        model.show(view);
        cx.notify();
    });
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
    fn the_sidebar_collapses_with_the_window_or_by_hand() {
        assert!(!is_collapsed(Panes::Three, false));
        assert!(is_collapsed(Panes::Three, true));
        assert!(is_collapsed(Panes::Two, false));
        assert!(is_collapsed(Panes::One, false));
    }
}
