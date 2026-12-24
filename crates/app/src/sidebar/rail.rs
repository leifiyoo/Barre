//! The narrow column of icons at the left edge. It holds what is used every
//! day. All other folders open from the title of the list.

use barre_core::protocol::View;
use gpui::prelude::FluentBuilder;
use gpui::{
    Action, App, Div, Entity, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, v_flex};

use super::unread_label;
use crate::keys;
use crate::layout::RAIL;
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::by_keyboard;

pub fn rail(model: &Entity<Model>, cx: &App) -> impl IntoElement + use<> {
    let look = *cx.look();
    let data = model.read(cx);
    let unread = data.unread();
    let views = [
        (View::AllInboxes, "Inbox", IconName::Tray, unread),
        (View::Flagged, "Flagged", IconName::Flag, 0),
        (View::AllSent, "Sent", IconName::Sent, 0),
    ];
    let views = views.map(|(view, name, icon, unread)| {
        let active = data.view == view;
        let model = model.clone();
        let spoken = match unread_label(unread) {
            Some(count) => format!("{name}, {count} unread"),
            None => name.to_owned(),
        };
        item(name, icon, name, cx)
            .aria_label(spoken)
            .aria_selected(active)
            .hover(move |item| item.bg(if active { look.selected } else { look.hover }))
            .when(active, |item| item.bg(look.selected).text_color(look.ink))
            .when(unread > 0, |item| item.child(dot(cx)))
            .on_click(move |_, _, cx| {
                model.update(cx, |model, cx| {
                    model.show(view.clone());
                    cx.notify();
                });
            })
    });
    let write = item("write", IconName::Write, "New mail", cx)
        .bg(look.accent)
        .text_color(look.on_accent)
        .hover(|item| item.bg(look.accent.opacity(0.9)))
        .on_click(runs(|| Box::new(keys::Write)));
    let update = data.update.version().map(|version| {
        let name = format!("Update to {version}");
        item("show-update", IconName::Download, name, cx)
            .hover(|item| item.bg(look.hover))
            .child(dot(cx))
            .on_click(runs(|| Box::new(keys::ShowUpdate)))
    });
    v_flex()
        .id("rail")
        .role(Role::Navigation)
        .aria_label("Barre")
        .w(look.size(RAIL))
        .h_full()
        .flex_none()
        .items_center()
        .py_2()
        .gap_1()
        .child(write)
        .child(div().h_2().flex_none())
        .children(views)
        .child(div().flex_1())
        .children(update)
        .child(
            item("search-everything", IconName::Search, "Search", cx)
                .hover(|item| item.bg(look.hover))
                .on_click(runs(|| Box::new(keys::SearchAll))),
        )
        .child(
            item("open-settings", IconName::Settings, "Settings", cx)
                .hover(|item| item.bg(look.hover))
                .on_click(runs(|| Box::new(keys::OpenSettings))),
        )
}

fn runs(
    action: fn() -> Box<dyn Action>,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut App) + 'static {
    move |_, window, cx| window.dispatch_action(action(), cx)
}

/// An icon alone. Its name shows when the pointer rests on it.
fn item(
    id: &'static str,
    icon: IconName,
    name: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let look = *cx.look();
    let name = name.into();
    by_keyboard(div().id(id), &look)
        .role(Role::Button)
        .aria_label(name.clone())
        .debug_selector(move || format!("rail-{id}"))
        .relative()
        .size(look.size(36.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(10.0))
        .text_color(look.ink_secondary)
        .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
        .child(Icon::new(icon).size(look.size(18.0)))
}

/// Something new waits behind the icon.
fn dot(cx: &App) -> impl IntoElement + use<> {
    let look = cx.look();
    div()
        .absolute()
        .top(look.size(7.0))
        .right(look.size(7.0))
        .size(px(6.0))
        .rounded_full()
        .bg(look.accent)
}
