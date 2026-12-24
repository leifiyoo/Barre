//! What settings pages are made of.

use barre_core::protocol::{Command, Settings};
use gpui::{
    AnyElement, App, Div, Entity, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::switch::Switch;
use gpui_component::{Sizable, h_flex, v_flex};

use super::rows::{Control, Row};
use crate::model::Model;
use crate::theme::ActiveLook;

/// Changes the settings at once. The engine stores them and reports them back.
pub fn change(model: &Entity<Model>, cx: &mut App, change: impl FnOnce(&mut Settings)) {
    model.update(cx, |model, cx| {
        change(&mut model.settings);
        model.send(Command::SetSettings(Box::new(model.settings.clone())));
        cx.notify();
    });
}

/// A title with its value on the right.
pub fn row(title: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    h_flex()
        .w_full()
        .min_h(cx.look().size(44.0))
        .gap_4()
        .justify_between()
        .border_b_1()
        .border_color(cx.look().hairline)
        .child(div().min_w_0().child(title.into()))
        .child(div().flex_none().child(value))
}

pub fn heading(text: &'static str, cx: &App) -> Div {
    div()
        .pt_6()
        .pb_1()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(cx.look().size(14.0))
        .child(text)
}

pub fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div().text_color(cx.look().ink_secondary).child(text.into())
}

pub fn rows(table: &'static [Row], model: &Entity<Model>, cx: &App) -> AnyElement {
    let all = table.iter().map(|entry| {
        let settings = &model.read(cx).settings;
        let model = model.clone();
        let value = match entry.control {
            Control::Switch { get, set } => switch(entry.title, get(settings), move |on, _, cx| {
                change(&model, cx, |settings| set(settings, on));
            }),
            Control::Pick { options, get, set } => {
                let names = options.iter().map(|name| (*name).into()).collect();
                picker(entry.title, names, get(settings), move |place, cx| {
                    change(&model, cx, |settings| set(settings, place));
                })
            }
        };
        row(entry.title, value, cx)
    });
    v_flex().w_full().children(all).into_any_element()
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
    let set = std::rc::Rc::new(set);
    Button::new(title.clone())
        .ghost()
        .small()
        .label(shown.clone())
        .dropdown_caret(true)
        .accessibility_label(format!("{title}: {shown}"))
        // Lines the text up with the switches.
        .mr(px(-8.0))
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
