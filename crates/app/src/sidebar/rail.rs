//! The sidebar: what is used every day, one click away. A small window shows
//! only its icons. All other folders open from the title of the list.

use std::rc::Rc;

use barre_core::protocol::View;
use gpui::prelude::FluentBuilder;
use gpui::{
    Action, App, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Transformation, Window, div, px,
    size,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, h_flex, v_flex};

use super::unread_label;
use crate::layout::{BAR, GAP, has_names, sidebar_width};
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::by_keyboard;
use crate::{keys, motion};

const HEIGHT: f32 = 36.0;
/// Between two places.
pub const SPACE: f32 = 4.0;

/// What a place in the sidebar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    Mail(View),
    /// The addresses that the user gives out.
    Addresses,
}

pub type Go = Rc<dyn Fn(Place, &mut Window, &mut App)>;

/// `go` shows a place. While the addresses are on screen, no view is chosen.
pub fn rail(
    model: &Entity<Model>,
    shows_addresses: bool,
    go: Go,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let look = *cx.look();
    let named = has_names(window, cx);
    let data = model.read(cx);
    let unread = data.unread();
    let update = data.update.version();
    let places = [
        (
            Place::Mail(View::AllInboxes),
            "Inbox",
            IconName::Tray,
            unread,
        ),
        (Place::Mail(View::Flagged), "Flagged", IconName::Flag, 0),
        (Place::Mail(View::AllDrafts), "Drafts", IconName::Drafts, 0),
        (Place::Mail(View::AllSent), "Sent", IconName::Sent, 0),
        (
            Place::Mail(View::AllArchived),
            "Archive",
            IconName::Archive,
            0,
        ),
        (Place::Addresses, "Hide My Email", IconName::At, 0),
    ];
    let now = match shows_addresses {
        true => Place::Addresses,
        false => Place::Mail(data.view.clone()),
    };
    let chosen = places.iter().position(|(goal, ..)| now == *goal);
    let views = places.map(|(goal, name, icon, unread)| {
        let active = now == goal;
        let count = unread_label(unread);
        let spoken = match &count {
            Some(count) => format!("{name}, {count} unread"),
            None => name.to_owned(),
        };
        let go = go.clone();
        let pop = motion::pop((name, 3_usize), active, window, cx);
        place_with(name, icon, name, named, pop, cx)
            .aria_label(spoken)
            .aria_selected(active)
            .when(active, |item| {
                item.text_color(look.ink).font_weight(FontWeight::MEDIUM)
            })
            .when(!active, |item| item.hover(|item| item.bg(look.hover)))
            .map(|item| match count {
                Some(count) if named => item.child(
                    div()
                        .flex_none()
                        .text_size(look.text_small())
                        .text_color(look.ink_secondary)
                        .child(count),
                ),
                Some(_) => item.child(dot(cx)),
                None => item,
            })
            .on_click(move |_, window, cx| go(goal.clone(), window, cx))
    });
    let update = update.map(|version| {
        let name = format!("Update to {version}");
        place("show-update", IconName::Download, name, named, cx)
            .hover(|item| item.bg(look.hover))
            .when(!named, |item| item.child(dot(cx)))
            .on_click(runs(|| Box::new(keys::ShowUpdate)))
    });
    let tools = [
        place("search-everything", IconName::Search, "Search", named, cx)
            .on_click(runs(|| Box::new(keys::SearchAll))),
        place("open-settings", IconName::Settings, "Settings", named, cx)
            .on_click(runs(|| Box::new(keys::OpenSettings))),
    ];
    let tools = tools.map(|tool| tool.hover(|item| item.bg(look.hover)));
    let pill = pill("rail-pill", chosen, window, cx);
    v_flex()
        .id("rail")
        .role(Role::Navigation)
        .aria_label("Barre")
        .w(sidebar_width(window, cx))
        .h_full()
        .flex_none()
        .px_3()
        .pb_3()
        // The first item stands beside the title of the list.
        .pt(px(GAP) + look.size((BAR - HEIGHT) / 2.0))
        .gap(px(SPACE))
        .child(
            v_flex()
                .relative()
                .gap(px(SPACE))
                .child(pill)
                .children(views),
        )
        .child(div().flex_1())
        .children(update)
        .children(tools)
}

/// Lies behind the chosen place and slides to the next one.
pub fn pill(
    id: &'static str,
    chosen: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let look = *cx.look();
    // Without a place it fades where it was.
    let last = window.use_keyed_state((id, 0_usize), cx, |_, _| 0);
    if let Some(place) = chosen {
        last.update(cx, |last, _| *last = place);
    }
    let place = *last.read(cx) as f32;
    let place = motion::follow((id, 1_usize), place, window, cx);
    let shown = motion::surface((id, 2_usize), chosen.is_some(), window, cx);
    let step = look.size(HEIGHT) + px(SPACE);
    div()
        .absolute()
        .left_0()
        .right_0()
        .top(step * place)
        .h(look.size(HEIGHT))
        .rounded(px(10.0))
        .bg(look.selected)
        .opacity(shown)
}

fn runs(
    action: fn() -> Box<dyn Action>,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| window.dispatch_action(action(), cx)
}

/// An icon with its name, or alone. Then the name shows when the pointer rests on it.
pub fn place(
    id: &'static str,
    icon: IconName,
    name: impl Into<SharedString>,
    named: bool,
    cx: &App,
) -> Stateful<Div> {
    place_with(id, icon, name, named, 1.0, cx)
}

fn place_with(
    id: &'static str,
    icon: IconName,
    name: impl Into<SharedString>,
    named: bool,
    pop: f32,
    cx: &App,
) -> Stateful<Div> {
    let look = *cx.look();
    let name = name.into();
    by_keyboard(h_flex().id(id), &look)
        .role(Role::Button)
        .aria_label(name.clone())
        .debug_selector(move || format!("rail-{id}"))
        .relative()
        .h(look.size(HEIGHT))
        .w_full()
        .flex_none()
        .gap_2p5()
        .rounded(px(10.0))
        .text_size(look.text())
        .text_color(look.ink_secondary)
        .map(|item| match named {
            true => item.px_2p5(),
            false => {
                let name = name.clone();
                item.justify_center()
                    .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
            }
        })
        .child(
            Icon::new(icon)
                .size(look.size(18.0))
                .flex_none()
                .transform(Transformation::scale(size(pop, pop))),
        )
        .when(named, |item| {
            item.child(div().flex_1().min_w_0().truncate().child(name))
        })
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
