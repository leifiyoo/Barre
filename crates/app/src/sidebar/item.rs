use barre_core::protocol::{AccountId, Role, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{Icon, h_flex};

use super::unread_label;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::by_keyboard;

/// A row that shows a view.
pub struct Entry {
    view: View,
    name: String,
    icon: IconName,
    unread: u32,
    inside: bool,
    /// Set for the line of an account: whether its folders are open, and whether
    /// something is wrong with it.
    account: Option<(AccountId, bool, bool)>,
}

impl Entry {
    pub fn new(view: View, name: &str, icon: IconName) -> Self {
        Self {
            view,
            name: name.to_owned(),
            icon,
            unread: 0,
            inside: false,
            account: None,
        }
    }

    pub fn unread(self, unread: u32) -> Self {
        Self { unread, ..self }
    }

    /// Belongs to the account above it.
    pub fn inside(self) -> Self {
        Self {
            inside: true,
            ..self
        }
    }

    pub fn heads(self, account: AccountId, open: bool, warn: bool) -> Self {
        Self {
            account: Some((account, open, warn)),
            ..self
        }
    }

    pub fn draw(self, model: &Entity<Model>, cx: &App) -> AnyElement {
        let look = *cx.look();
        let active = self.account.is_none() && model.read(cx).view == self.view;
        let count = unread_label(self.unread);
        let mut spoken = self.name.clone();
        if let Some(count) = &count {
            spoken.push_str(&format!(", {count} unread"));
        }
        let warn = self.account.is_some_and(|(.., warn)| warn);
        if warn {
            spoken.push_str(", needs attention");
        }
        let id: ElementId = match (self.account, &self.view) {
            (Some((id, ..)), _) => ("account", id.0 as u64).into(),
            (None, View::Folder(id)) => ("folder", id.0 as u64).into(),
            (None, _) => SharedString::from(self.name.clone()).into(),
        };
        let (model, view) = (model.clone(), self.view);
        line(id, self.icon, self.name.into(), cx)
            .role(match self.account {
                Some(_) => gpui::Role::Button,
                None => gpui::Role::ListItem,
            })
            .aria_label(spoken)
            .aria_selected(active)
            .when_some(self.account, |row, (_, open, _)| row.aria_expanded(open))
            .when(self.inside, |row| row.pl(look.size(20.0)))
            .when(active, |row| {
                row.bg(look.selected).font_weight(FontWeight::MEDIUM)
            })
            .when(warn, |row| {
                row.child(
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
            .on_click(move |_, _, cx| {
                model.update(cx, |model, cx| {
                    model.show(view.clone());
                    cx.notify();
                });
            })
            .into_any_element()
    }
}

/// An icon and a name.
pub fn line(
    id: impl Into<ElementId>,
    icon: IconName,
    name: SharedString,
    cx: &App,
) -> Stateful<Div> {
    let look = *cx.look();
    by_keyboard(h_flex().id(id), &look)
        .h(look.size(28.0))
        .w_full()
        .flex_none()
        .px_2()
        .gap_2()
        .rounded(px(8.0))
        .text_size(look.text())
        .hover(|row| row.bg(look.hover))
        .child(
            Icon::new(icon)
                .size(look.size(16.0))
                .flex_none()
                .text_color(look.ink_secondary),
        )
        .child(div().flex_1().min_w_0().truncate().child(name))
}

pub fn folder_icon(role: Option<Role>) -> IconName {
    match role {
        Some(Role::Inbox | Role::All) => IconName::Tray,
        Some(Role::Sent) => IconName::Sent,
        Some(Role::Drafts) => IconName::Drafts,
        Some(Role::Archive) => IconName::Archive,
        Some(Role::Trash) => IconName::Trash,
        Some(Role::Spam) => IconName::Spam,
        Some(Role::Flagged) => IconName::Flag,
        None => IconName::Folder,
    }
}
