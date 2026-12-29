//! The sidebar: what is used every day, one click away. A small window shows
//! only its icons. All other folders open from the title of the list.

use barre_i18n::{t, tf};
use std::rc::Rc;

use barre_core::protocol::{Role as Kind, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    Action, App, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Transformation, Window, div, px,
    size,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, h_flex, v_flex};

use super::{manage, unread_label};
use crate::drag::{self, Goal};
use crate::layout::{BAR, GAP, has_names, lights, sidebar_width};
use crate::model::Model;
use crate::theme::{self, ActiveLook, IconName};
use crate::ui::{RightClick, by_keyboard, drag_area};
use crate::{keys, motion};

const HEIGHT: f32 = 36.0;
/// The room of a place beside its icon, the icon and the room up to its name.
/// The mark and the name above the places take their lines from these.
const PAD: f32 = 10.0;
const ICON: f32 = 18.0;
const AFTER: f32 = 10.0;
/// The tile of the mark at the top.
const TILE: f32 = 22.0;
/// Room between the mark and the first place.
const BELOW_BRAND: f32 = 8.0;
/// Between two places.
pub const SPACE: f32 = 4.0;

pub type Go = Rc<dyn Fn(View, &mut Window, &mut App)>;

/// `go` shows a view.
pub fn rail(
    model: &Entity<Model>,
    go: Go,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let look = *cx.look();
    let named = has_names(window, cx);
    let data = model.read(cx);
    let unread = data.unread();
    let update = data.update.waiting();
    let inboxes = manage::Offers::all_inboxes(data);
    let places = [
        (View::AllInboxes, t("Inbox"), IconName::Tray, unread),
        (View::Flagged, t("Pinned"), IconName::Flag, 0),
        (View::AllDrafts, t("Drafts"), IconName::Drafts, 0),
        (View::AllSent, t("Sent"), IconName::Sent, 0),
        (View::AllArchived, t("Archive"), IconName::Archive, 0),
        (View::AllTrash, t("Trash"), IconName::Trash, 0),
    ];
    let now = place_of(data);
    let chosen = places.iter().position(|(goal, ..)| now == *goal);
    let views = places.map(|(goal, name, icon, unread)| {
        let active = now == goal;
        let count = unread_label(unread);
        let spoken = match &count {
            Some(count) => tf("{name}, {n} unread", &[("name", name), ("n", count)]),
            None => name.to_owned(),
        };
        let go = go.clone();
        let pop = motion::pop((name, 3_usize), active, window, cx);
        let icon = match active {
            true => icon.filled(),
            false => icon,
        };
        let item = place_with(name, icon, name, named, pop, cx);
        let item = match goal {
            View::AllInboxes => {
                let menu = manage::folder_menu(model.clone(), inboxes.clone(), name.to_owned());
                item.right_click(menu)
            }
            View::AllArchived => drag::target(item, model, Goal::Archive, cx),
            View::AllTrash => drag::target(item, model, Goal::Trash, cx),
            _ => item,
        };
        item.aria_label(spoken)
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
    // The only place that says so. Which version it is, is under About.
    let update = update.map(|_| {
        place(
            "show-update",
            IconName::Download,
            t("Update available"),
            named,
            cx,
        )
        .text_color(look.link)
        .hover(|item| item.bg(look.hover))
        .when(!named, |item| item.child(dot(cx)))
        .on_click(runs(|| Box::new(keys::ShowUpdate)))
    });
    let tools = [
        place(
            "search-everything",
            IconName::Search,
            t("Search"),
            named,
            cx,
        )
        .on_click(runs(|| Box::new(keys::SearchAll))),
        place(
            "open-settings",
            IconName::Settings,
            t("Settings"),
            named,
            cx,
        )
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
        .gap(px(SPACE))
        // Under the buttons of the window, where macOS has them on the app.
        .child(drag_area("rail-lights").flex_none().h(lights(window)))
        .child(brand(named, lights(window) > px(0.0), cx))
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

/// The mark and the name, in the line of the list's title. The mark starts where
/// the background of a place starts, and the name where the names of the places
/// start. Under the buttons of macOS it sits closer to them.
fn brand(named: bool, lowered: bool, cx: &App) -> impl IntoElement + use<> {
    let look = *cx.look();
    let tile = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .debug_selector(|| "rail-mark".into())
        .size(look.size(TILE))
        .rounded(look.size(6.0))
        .bg(theme::brand())
        .child(
            Icon::new(IconName::Mark)
                .size(look.size(16.0))
                .text_color(gpui::white()),
        );
    let room = if lowered { HEIGHT } else { BAR };
    drag_area("brand")
        .flex()
        .flex_none()
        .items_center()
        .h(px(GAP) + look.size(room))
        .pt(px(GAP))
        .mb(px(BELOW_BRAND))
        .map(|row| match named {
            true => {
                // As wide as what a place has before its name. The mark stands in
                // the middle above the icons of the places.
                let lead = px(PAD) + look.size(ICON) + px(AFTER);
                let before = px(PAD) + (look.size(ICON) - look.size(TILE)) / 2.0;
                let name = div()
                    .debug_selector(|| "rail-name".into())
                    .text_size(look.size(18.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(look.ink)
                    .child("Barre");
                row.child(div().flex_none().w(lead).pl(before).child(tile))
                    .child(name)
            }
            false => row.justify_center().child(tile),
        })
}

/// The place that is marked. The folder of one account counts as the place for
/// all of its kind, so the mark goes along when it is chosen elsewhere.
fn place_of(data: &Model) -> View {
    let View::Folder(id) = data.view else {
        return data.view.clone();
    };
    match data.folder(id).and_then(|folder| folder.role) {
        Some(Kind::Inbox) => View::AllInboxes,
        Some(Kind::Flagged) => View::Flagged,
        Some(Kind::Drafts) => View::AllDrafts,
        Some(Kind::Sent) => View::AllSent,
        Some(Kind::Archive) => View::AllArchived,
        Some(Kind::Trash) => View::AllTrash,
        Some(Kind::All | Kind::Spam) | None => data.view.clone(),
    }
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
        .gap(px(AFTER))
        .rounded(px(10.0))
        .text_size(look.text())
        .text_color(look.ink_secondary)
        .map(|item| match named {
            true => item.px(px(PAD)),
            false => {
                let name = name.clone();
                item.justify_center()
                    .tooltip(move |window, cx| Tooltip::new(name.clone()).build(window, cx))
            }
        })
        .child(
            Icon::new(icon)
                .size(look.size(ICON))
                .flex_none()
                .transform(Transformation::scale(size(pop, pop))),
        )
        .when(named, |item| {
            item.child(
                div()
                    .debug_selector(move || format!("rail-{id}-name"))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(name),
            )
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

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn the_mark_and_the_name_stand_on_the_lines_of_the_places(cx: &mut TestAppContext) {
        let (_, cx) = open(DemoState::Normal, cx);
        cx.run_until_parked();
        let left = |cx: &mut gpui::VisualTestContext, what| cx.debug_bounds(what).unwrap().origin.x;
        let middle =
            |cx: &mut gpui::VisualTestContext, what| cx.debug_bounds(what).unwrap().center().x;
        // The icon of a place starts where its background does, plus the padding.
        let icon = left(cx, "rail-Inbox") + px(PAD + ICON / 2.0);
        assert_eq!(middle(cx, "rail-mark"), icon);
        assert_eq!(left(cx, "rail-name"), left(cx, "rail-Inbox-name"));
    }

    #[gpui::test]
    fn the_mark_goes_along_to_the_folder_of_one_account(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let sent = model.read_with(cx, |model, _| {
            let mut all = model.folders.values().flatten();
            all.find(|folder| folder.role == Some(Kind::Sent))
                .map(|folder| folder.id)
        });
        let sent = sent.unwrap();
        model.update(cx, |model, _| model.show(View::Folder(sent)));
        assert_eq!(
            model.read_with(cx, |model, _| place_of(model)),
            View::AllSent
        );
    }
}
