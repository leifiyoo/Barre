//! What settings pages are made of.

use barre_i18n::t;
use std::rc::Rc;
use std::time::Instant;

use barre_core::protocol::{Command, Settings};
use gpui::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, ScrollHandle,
    SharedString, Styled, canvas, div, point, px,
};
use gpui_component::{h_flex, v_flex};

use super::rows::{Control, Row};
use crate::model::Model;
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::{dropdown, letters, menu_item, plain_button, segments, switch};

/// The corners of a group.
pub const ROUND: f32 = 16.0;

/// Room left below a form that was scrolled into view.
const BELOW: f32 = 24.0;

/// Lies over a form that was opened at `since`, and scrolls the page along while it
/// unfolds, until all of it shows. Later the page stays where the user puts it.
pub fn reveal(page: &ScrollHandle, since: Option<Instant>) -> impl IntoElement + use<> {
    let page = page.clone();
    let fresh = since.is_some_and(|since| since.elapsed() < motion::UNFOLD * 2);
    canvas(
        move |bounds, window, _| {
            if !fresh {
                return;
            }
            let shown = page.bounds();
            let over = bounds.bottom() + px(BELOW) - shown.bottom();
            // Its start stays on screen, also if it is higher than the window.
            let more = over.min(bounds.top() - shown.top());
            if more > px(0.5) {
                let at = page.offset();
                page.set_offset(point(at.x, at.y - more));
            }
            window.on_next_frame(|window, _| window.refresh());
        },
        |_, (), _, _| (),
    )
    .absolute()
    .size_full()
}

/// Changes the settings at once. The engine stores them and reports them back.
pub fn change(model: &Entity<Model>, cx: &mut App, change: impl FnOnce(&mut Settings)) {
    model.update(cx, |model, cx| {
        change(&mut model.settings);
        model.send(Command::SetSettings(Box::new(model.settings.clone())));
        cx.notify();
    });
}

/// The same with a gray line below the title, for what a title cannot say.
pub fn row_with_note(
    title: impl Into<SharedString>,
    note: impl Into<SharedString>,
    value: impl IntoElement,
    cx: &App,
) -> Div {
    let (title, note) = (title.into(), note.into());
    if note.is_empty() {
        return row(title, value, cx);
    }
    let words = v_flex()
        .flex_1()
        .min_w(cx.look().size(120.0))
        .child(title)
        .child(quiet(note, cx).text_size(cx.look().text_small()));
    h_flex()
        .w_full()
        .min_h(cx.look().size(52.0))
        // In a small window the value goes below if it is wide.
        .flex_wrap()
        .py_2()
        .gap_x_4()
        .gap_y_2()
        .child(words)
        .child(div().flex_none().child(value))
}

/// A title with its value on the right.
pub fn row(title: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(cx.look().size(52.0))
        // Only in a narrow window does the value go below, still on the right.
        .flex_wrap()
        .py_2()
        .gap_x_4()
        .gap_y_2()
        // A long title breaks into lines and leaves the value beside it.
        .child(
            div()
                .flex_1()
                .min_w(cx.look().size(120.0))
                .child(title.into()),
        )
        .child(div().flex_none().ml_auto().child(value))
}

pub fn heading(text: &'static str, cx: &App) -> Div {
    div()
        .pt_8()
        .pb_3()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(cx.look().size(16.0))
        .child(text)
}

pub fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_color(cx.look().ink_secondary).child(text.into())
}

/// The rows of a table, to be put into a group.
pub fn lines(table: &'static [Row], model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    let all = table.iter().map(|entry| {
        let settings = &model.read(cx).settings;
        let model = model.clone();
        let value = match entry.control {
            Control::Switch { get, set } => {
                switch(t(entry.title), get(settings), move |on, _, cx| {
                    change(&model, cx, |settings| set(settings, on));
                })
            }
            Control::Pick { options, get, set } => {
                let names: Vec<SharedString> = options.iter().map(|name| t(name).into()).collect();
                let chosen = get(settings);
                let set = move |place, cx: &mut App| {
                    change(&model, cx, |settings| set(settings, place));
                };
                // More words would not fit beside the title in a small window.
                let length: f32 = options.iter().map(|name| letters(t(name))).sum();
                match options.len() <= 3 && length <= 20.0 {
                    true => segments(&t(entry.title).into(), &names, chosen, &Rc::new(set), cx),
                    false => picker(t(entry.title), names, chosen, set),
                }
            }
        };
        row(t(entry.title), value, cx).into_any_element()
    });
    all.collect()
}

/// Rows that belong together, on a fill of their own.
pub fn group(rows: impl IntoIterator<Item = impl IntoElement>, cx: &App) -> AnyElement {
    let look = cx.look();
    v_flex()
        .w_full()
        .px_4()
        .py_1()
        .rounded(px(ROUND))
        .border_1()
        .border_color(look.edge())
        .bg(look.ink.opacity(0.035))
        .children(rows)
        .into_any_element()
}

/// Shows the chosen value and opens a menu with all of them.
pub fn picker(
    title: impl Into<SharedString>,
    options: Vec<SharedString>,
    chosen: usize,
    set: impl Fn(usize, &mut App) + 'static,
) -> AnyElement {
    let title = title.into();
    let shown = options.get(chosen).cloned().unwrap_or_default();
    let set = Rc::new(set);
    let button = plain_button(title.clone(), shown.clone())
        .dropdown_caret(true)
        .accessibility_label(format!("{title}: {shown}"));
    dropdown(title, button, gpui::Anchor::TopRight, move |menu, _, _| {
        let all = options.iter().enumerate();
        all.fold(menu, |menu, (place, name)| {
            let set = set.clone();
            menu.item(
                menu_item(name.clone(), None)
                    .checked(place == chosen)
                    .on_click(move |_, _, cx| set(place, cx)),
            )
        })
    })
    .into_any_element()
}
