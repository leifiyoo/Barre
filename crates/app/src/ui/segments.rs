use std::rc::Rc;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::h_flex;

use super::by_keyboard;
use crate::motion;
use crate::theme::ActiveLook;

/// A few short choices side by side, so that nobody has to open a menu to see them.
pub fn segments(
    title: &SharedString,
    options: &[SharedString],
    chosen: usize,
    set: &Rc<impl Fn(usize, &mut App) + 'static>,
    _: &App,
) -> AnyElement {
    let segments = Segments {
        title: title.clone(),
        options: options.to_vec(),
        chosen,
        set: set.clone(),
    };
    segments.into_any_element()
}

type Set = dyn Fn(usize, &mut App);

#[derive(IntoElement)]
struct Segments {
    title: SharedString,
    options: Vec<SharedString>,
    chosen: usize,
    set: Rc<Set>,
}

impl RenderOnce for Segments {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = *cx.look();
        let Self {
            title,
            options,
            chosen,
            set,
        } = self;
        // All are as wide as the longest, so the thumb only has to slide.
        let longest = options.iter().map(|name| name.chars().count()).max();
        let width = look.size(longest.unwrap_or(1) as f32 * 7.6 + 28.0);
        let place = motion::follow(
            SharedString::from(format!("{title}-thumb")),
            chosen as f32,
            window,
            cx,
        );
        let thumb = div()
            .absolute()
            .top(px(3.0))
            .left(px(3.0) + width * place)
            .w(width)
            .h(look.size(28.0))
            .rounded_full()
            .border_1()
            .border_color(look.edge())
            // Lighter than the track in both modes.
            .bg(look.raised());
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
            .w(width)
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .map(|item| match active {
                true => item.font_weight(FontWeight::MEDIUM).text_color(look.ink),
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
            .relative()
            .flex_none()
            .p(px(3.0))
            .rounded_full()
            .bg(look.fill())
            .child(thumb)
            .children(all)
    }
}
