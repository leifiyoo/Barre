use std::rc::Rc;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::h_flex;

use super::by_keyboard;
use crate::theme::ActiveLook;

/// A few short choices side by side, so that nobody has to open a menu to see them.
pub fn segments(
    title: &SharedString,
    options: &[SharedString],
    chosen: usize,
    set: &Rc<impl Fn(usize, &mut App) + 'static>,
    cx: &App,
) -> AnyElement {
    let look = *cx.look();
    let all = options.iter().enumerate().map(|(place, name)| {
        let set = set.clone();
        let active = place == chosen;
        by_keyboard(
            div().id(SharedString::from(format!("{title}-{name}"))),
            &look,
        )
        .role(Role::RadioButton)
        .aria_label(name.clone())
        .debug_selector({
            let name = name.clone();
            move || format!("segment-{name}")
        })
        .aria_selected(active)
        .h(look.size(28.0))
        .px_3()
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(match active {
            true => look.edge(),
            false => look.edge().opacity(0.0),
        })
        .map(|item| match active {
            // Lighter than the track in both modes.
            true => item
                .bg(look.raised())
                .font_weight(FontWeight::MEDIUM)
                .text_color(look.ink),
            false => item
                .text_color(look.ink_secondary)
                .hover(|item| item.text_color(look.ink)),
        })
        .on_click(move |_, _, cx| set(place, cx))
        .child(name.clone())
    });
    h_flex()
        .id(title.clone())
        .role(Role::RadioGroup)
        .aria_label(title.clone())
        .flex_none()
        .p(px(3.0))
        .gap_0p5()
        .rounded_full()
        .bg(look.fill())
        .children(all)
        .into_any_element()
}
