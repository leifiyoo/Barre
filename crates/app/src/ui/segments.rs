use std::rc::Rc;

use barre_glass::{Material, Spring};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, ClickEvent, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    px,
};
use gpui_component::h_flex;

use super::by_keyboard;
use super::lens::{Sizes, Thumb, follow_pointer, thumb, whole};
use crate::theme::ActiveLook;

const HEIGHT: f32 = 32.0;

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

/// How long a word is, in Latin letters. The signs of Chinese, Japanese and
/// Korean are almost twice as wide.
pub fn letters(name: &str) -> f32 {
    let each = name.chars().map(|one| match one >= '\u{2E80}' {
        true => 1.8,
        false => 1.0,
    });
    each.sum()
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
        let longest = options.iter().map(|name| letters(name)).fold(1.0, f32::max);
        let width = look.size(longest * 7.6 + 28.0).as_f32();
        let width = whole(width, window);
        let height = whole(look.size(HEIGHT).as_f32(), window);
        let zoom = height / 32.0;
        let inset = whole(2.0 * zoom, window);
        let rest = [width - 2.0 * inset, height - 2.0 * inset];
        let sizes = Sizes {
            rest,
            lifted: match look.glass {
                Some(_) => [rest[0] + 24.0 * zoom, rest[1] + 16.0 * zoom],
                None => [rest[0] + 6.0 * zoom, rest[1] + 6.0 * zoom],
            },
        };
        let center = move |place: usize| (place as f32 + 0.5) * width;
        let last = options.len().saturating_sub(1);
        let thumb = thumb(
            SharedString::from(format!("{title}-thumb")),
            window,
            cx,
            || {
                Thumb::new(
                    Material::Lens,
                    Spring::new(center(chosen), (0.26, 0.85)),
                    width,
                )
            },
        );
        let over = move |x: f32| ((x / width).max(0.0) as usize).min(last);
        thumb.update(cx, |thumb, cx| {
            // Another text size, which is no way to travel.
            if thumb.width.target() != width {
                thumb.width.jump(width);
                thumb.x.jump(center(chosen));
            }
            match thumb.wanted() {
                Some(wanted) => thumb.pull(wanted, center(0), center(last)),
                None => {
                    if thumb.x.target() != center(chosen) {
                        thumb.hop();
                    }
                    thumb.x.to_in(center(chosen), (0.26, 0.85));
                }
            }
            thumb.step(sizes, window, cx);
        });
        let (pill, glass) = {
            let thumb = thumb.read(cx);
            (
                // Lighter than the track in both modes.
                thumb
                    .pill(height / 2.0, sizes, look.raised(), cx)
                    .border_1()
                    .border_color(look.edge()),
                thumb.glass(height / 2.0, sizes, cx),
            )
        };
        let drop = set.clone();
        let follow = follow_pointer(&thumb, move |wanted, _, cx| {
            if over(wanted) != chosen {
                drop(over(wanted), cx);
            }
        });
        let all = options.iter().enumerate().map(|(place, name)| {
            let (set, pressed) = (set.clone(), thumb.clone());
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
            .h(px(height))
            .w(px(width))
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
            // The thumb comes to any of them at once and can be pulled on from there.
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                pressed.update(cx, |thumb, cx| {
                    thumb.press(event.position.x, center(place), cx);
                });
            })
            // For the mouse, letting go of the thumb chooses.
            .on_click(move |event, _, cx| {
                if !active && !matches!(event, ClickEvent::Mouse(_)) {
                    set(place, cx);
                }
            })
            .child(name.clone())
        });
        h_flex()
            .id(title.clone())
            .role(Role::RadioGroup)
            .aria_label(title.clone())
            .relative()
            .flex_none()
            .rounded_full()
            .bg(look.track())
            .child(pill)
            .children(all)
            .children(glass)
            .child(follow)
    }
}
