use barre_core::protocol::{Role, View};
use barre_i18n::tf;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, Stateful, StatefulInteractiveElement, Styled, div,
};
use gpui_component::{Icon, h_flex};

use super::{manage, unread_label};
use crate::drag::{self, Goal};
use crate::model::Model;
use crate::theme::{ActiveLook, IconName, concentric};
use crate::ui::RightClick;
use crate::ui::by_keyboard;

/// A row that shows a view.
pub struct Entry {
    view: View,
    name: String,
    icon: IconName,
    unread: u32,
    /// What a right click offers.
    menu: Option<manage::Offers>,
}

impl Entry {
    pub fn new(view: View, name: &str, icon: IconName) -> Self {
        Self {
            view,
            name: name.to_owned(),
            icon,
            unread: 0,
            menu: None,
        }
    }

    pub fn unread(self, unread: u32) -> Self {
        Self { unread, ..self }
    }

    pub fn with_menu(self, menu: Option<manage::Offers>) -> Self {
        Self { menu, ..self }
    }

    pub fn draw(self, model: &Entity<Model>, cx: &App) -> AnyElement {
        let look = *cx.look();
        let active = model.read(cx).view == self.view;
        let count = unread_label(self.unread);
        let mut spoken = self.name.clone();
        if let Some(count) = &count {
            spoken.push_str(&tf(", {n} unread", &[("n", count)]));
        }
        let id: ElementId = match &self.view {
            View::Folder(id) => ("folder", id.0 as u64).into(),
            _ => SharedString::from(self.name.clone()).into(),
        };
        let menu = self
            .menu
            .map(|offers| manage::folder_menu(model.clone(), offers, self.name.clone()));
        let (folder, goal) = match self.view {
            View::Folder(id) => (id.0, Some(Goal::Folder(id))),
            _ => (0, None),
        };
        let target = model.clone();
        let (model, view) = (model.clone(), self.view);
        let icon = match active {
            true => self.icon.filled(),
            false => self.icon,
        };
        let row = line(id, icon, self.name.into(), cx)
            .role(gpui::Role::ListItem)
            .aria_label(spoken)
            .aria_selected(active)
            .when(active, |row| {
                row.bg(look.ink.opacity(0.1))
                    .font_weight(FontWeight::MEDIUM)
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
            });
        let row = match goal {
            Some(goal) => drag::target(row, &target, goal, cx)
                .debug_selector(move || format!("folder-{folder}")),
            // Not a place that mail can go to.
            None => row.when(target.read(cx).carrying(cx), |row| row.opacity(0.4)),
        };
        match menu {
            Some(menu) => row.right_click(menu).into_any_element(),
            None => row.into_any_element(),
        }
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
        .h(look.size(36.0))
        .w_full()
        .flex_none()
        .px_3()
        .gap_3()
        .rounded(concentric(super::ROUND, 6.0))
        .text_size(look.text())
        // A tint, because glass has no color of its own.
        .hover(|row| row.bg(look.ink.opacity(0.06)))
        .child(
            Icon::new(icon)
                .size(look.size(16.0))
                .flex_none()
                .text_color(look.ink.opacity(0.75)),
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
