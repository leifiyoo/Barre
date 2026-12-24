//! What settings pages are made of.

use std::rc::Rc;

use barre_core::protocol::{Command, Settings};
use gpui::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::switch::Switch;
use gpui_component::{h_flex, v_flex};

use super::rows::{Control, Row};
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::{plain_button, segments};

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
    title: &'static str,
    note: &'static str,
    value: impl IntoElement,
    cx: &App,
) -> Div {
    if note.is_empty() {
        return row(title, value, cx);
    }
    let words = v_flex()
        .flex_1()
        .min_w(cx.look().size(160.0))
        .py_2()
        .child(title)
        .child(quiet(note, cx).text_size(cx.look().text_small()));
    h_flex()
        .w_full()
        .min_h(cx.look().size(52.0))
        .gap_4()
        .child(words)
        .child(div().flex_none().child(value))
}

/// A title with its value on the right.
pub fn row(title: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(cx.look().size(52.0))
        .flex_wrap()
        .gap_4()
        .justify_between()
        .child(div().min_w_0().child(title.into()))
        .child(div().flex_none().child(value))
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

pub fn rows(table: &'static [Row], model: &Entity<Model>, cx: &App) -> AnyElement {
    group(lines(table, model, cx), cx)
}

/// The rows alone, for a group that has others too.
pub fn lines(table: &'static [Row], model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    let all = table.iter().map(|entry| {
        let settings = &model.read(cx).settings;
        let model = model.clone();
        let value = match entry.control {
            Control::Switch { get, set } => switch(entry.title, get(settings), move |on, _, cx| {
                change(&model, cx, |settings| set(settings, on));
            }),
            Control::Pick { options, get, set } => {
                let names: Vec<SharedString> = options.iter().map(|name| (*name).into()).collect();
                let chosen = get(settings);
                let set = move |place, cx: &mut App| {
                    change(&model, cx, |settings| set(settings, place));
                };
                // More words would not fit beside the title in a small window.
                let length: usize = options.iter().map(|name| name.chars().count()).sum();
                match options.len() <= 3 && length <= 20 {
                    true => segments(&entry.title.into(), &names, chosen, &Rc::new(set), cx),
                    false => picker(entry.title, names, chosen, set),
                }
            }
        };
        row_with_note(entry.title, entry.note, value, cx).into_any_element()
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
        .rounded(px(16.0))
        .border_1()
        .border_color(look.edge())
        .bg(look.ink.opacity(0.035))
        .children(rows)
        .into_any_element()
}

pub fn switch(
    title: impl Into<SharedString>,
    on: bool,
    set: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let title = title.into();
    Switch::new(title.clone())
        .checked(on)
        .accessibility_label(title)
        .on_change(move |on, window, cx| set(*on, window, cx))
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
    plain_button(title.clone(), shown.clone())
        .dropdown_caret(true)
        .accessibility_label(format!("{title}: {shown}"))
        .dropdown_menu_with_anchor(gpui::Anchor::TopRight, move |menu, _, _| {
            let all = options.iter().enumerate();
            all.fold(menu, |menu, (place, name)| {
                let set = set.clone();
                menu.item(
                    PopupMenuItem::new(name.clone())
                        .checked(place == chosen)
                        .on_click(move |_, _, cx| set(place, cx)),
                )
            })
        })
        .into_any_element()
}
