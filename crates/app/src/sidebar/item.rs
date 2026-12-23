use barre_core::protocol::{Role, View};
use gpui::{
    AnyElement, App, ElementId, Entity, FontWeight, IntoElement, ParentElement, Styled, Window, div,
};
use gpui_component::sidebar::{SidebarGroup, SidebarItem, SidebarMenu, SidebarMenuItem};
use gpui_component::{Collapsible, Icon};

use super::{show, unread_label};
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};

/// One block of the sidebar: the views on top, or the folders of an account.
#[derive(Clone)]
pub enum Section {
    Top(Box<SidebarMenu>),
    Account(SidebarGroup<SidebarMenu>),
}

impl Collapsible for Section {
    fn is_collapsed(&self) -> bool {
        match self {
            Self::Top(menu) => menu.is_collapsed(),
            Self::Account(group) => group.is_collapsed(),
        }
    }

    fn collapsed(self, collapsed: bool) -> Self {
        match self {
            Self::Top(menu) => Self::Top(Box::new(menu.collapsed(collapsed))),
            Self::Account(group) => Self::Account(group.collapsed(collapsed)),
        }
    }
}

impl SidebarItem for Section {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let element: AnyElement = match self {
            Self::Top(menu) => menu.render(id, window, cx).into_any_element(),
            Self::Account(group) => group.render(id, window, cx).into_any_element(),
        };
        element
    }
}

/// A row that shows `view`. The icon is filled while it does.
pub fn entry(
    model: &Entity<Model>,
    view: View,
    name: &str,
    icon: IconName,
    filled: IconName,
    unread: u32,
    cx: &App,
) -> SidebarMenuItem {
    let look = *cx.look();
    let active = model.read(cx).view == view;
    let count = unread_label(unread);
    let spoken = match &count {
        Some(count) => format!("{name}, {count} unread"),
        None => name.to_owned(),
    };
    let model = model.clone();
    SidebarMenuItem::new(name.to_owned())
        .icon(Icon::new(if active { filled } else { icon }).size(look.size(16.0)))
        .active(active)
        .accessibility_label(spoken)
        .h(look.size(28.0))
        .py_0()
        .text_size(look.text())
        .suffix(move |_, _| {
            div()
                .text_size(look.size(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(look.ink_secondary)
                .children(count.clone())
        })
        .on_click(move |_, _, cx| show(&model, view.clone(), cx))
}

/// The icon of a folder, normal and filled.
pub fn folder_icon(role: Option<Role>) -> (IconName, IconName) {
    match role {
        Some(Role::Inbox | Role::All) => (IconName::Tray, IconName::TrayFill),
        Some(Role::Sent) => (IconName::Sent, IconName::SentFill),
        Some(Role::Drafts) => (IconName::Drafts, IconName::DraftsFill),
        Some(Role::Archive) => (IconName::Archive, IconName::ArchiveFill),
        Some(Role::Trash) => (IconName::Trash, IconName::TrashFill),
        Some(Role::Spam) => (IconName::Spam, IconName::SpamFill),
        Some(Role::Flagged) => (IconName::Flag, IconName::FlagFill),
        None => (IconName::Folder, IconName::FolderFill),
    }
}
