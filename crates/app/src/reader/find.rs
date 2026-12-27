//! Ctrl F looks for a word in the open mail. A small field appears above it and
//! leaves with Esc.

use barre_i18n::t;
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, AppContext, Bounds, BoxShadow, Context, Entity, Focusable, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, ScrollHandle, StatefulInteractiveElement, Styled,
    Subscription, Window, canvas, div, point, px,
};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Sizable, h_flex};

use super::ReaderPane;
use crate::layout::BAR;
use crate::theme::{ActiveLook, IconName, concentric};
use crate::ui::icon_button;

/// Behind every place, and behind the one that the user is at.
pub const TINT: f32 = 0.3;
pub const TINT_HERE: f32 = 0.6;
/// The corners of the card and its padding.
const ROUND: f32 = 12.0;
const EDGE: f32 = 4.0;

pub struct Find {
    input: Entity<InputState>,
    /// What was looked for last.
    last: String,
    /// The number of the place that the user is at, from 0.
    pub current: usize,
    /// How many places the last frame found.
    pub total: Rc<Cell<usize>>,
    /// The mail still has to scroll to the current place.
    pub jump: Rc<Cell<bool>>,
    _events: Subscription,
}

impl Find {
    pub fn needle(&self, cx: &gpui::App) -> String {
        self.input.read(cx).value().to_string()
    }
}

/// Scrolls so that `target` can be seen, once after each jump.
pub fn reveal(
    jump: &Cell<bool>,
    (down, sideways): (&ScrollHandle, &ScrollHandle),
    target: Bounds<Pixels>,
    window: &mut Window,
) {
    if !jump.replace(false) {
        return;
    }
    let view = down.bounds();
    // The bar and the field float over the top.
    let top = view.top() + px(BAR * 2.0);
    let mut moved = false;
    if target.top() < top || target.bottom() > view.bottom() {
        let offset = down.offset();
        let by = view.top() + view.size.height / 3.0 - target.top();
        down.set_offset(point(offset.x, (offset.y + by).min(px(0.0))));
        moved = true;
    }
    // Only a mail that is larger than its place moves to the side.
    let view = sideways.bounds();
    let is_wide = sideways.max_offset().x > px(0.0);
    if is_wide && (target.left() < view.left() || target.right() > view.right()) {
        let offset = sideways.offset();
        let by = view.left() + view.size.width / 3.0 - target.left();
        sideways.set_offset(point((offset.x + by).min(px(0.0)), offset.y));
        moved = true;
    }
    if moved {
        window.on_next_frame(|window, _| window.refresh());
    }
}

/// Watches where a block of text stands, to scroll to a place in it. `part` says how
/// far down in the block the place is, from 0 to 1.
pub fn spot(
    jump: Rc<Cell<bool>>,
    scroll: (ScrollHandle, ScrollHandle),
    part: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let target = Bounds {
                origin: bounds.origin + point(px(0.0), bounds.size.height * part),
                size: gpui::size(bounds.size.width, px(20.0)),
            };
            reveal(&jump, (&scroll.0, &scroll.1), target, window);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl ReaderPane {
    /// Opens the field, or goes back into it.
    pub fn start_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.model.read(cx).opened.is_none() {
            return;
        }
        if let Some(find) = &self.find {
            let input = find.input.clone();
            input.update(cx, |input, cx| {
                input.set_selected_range(0..input.value().len(), cx);
            });
            window.focus(&input.focus_handle(cx), cx);
            return;
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t("Find")));
        let events = cx.subscribe_in(&input, window, |this, _, event, _, cx| match event {
            InputEvent::PressEnter { shift, .. } => this.find_next(!shift, cx),
            InputEvent::Change => {
                // The field also says so after Enter.
                let Some(find) = &mut this.find else {
                    return;
                };
                let needle = find.needle(cx);
                if needle != find.last {
                    find.last = needle;
                    find.current = 0;
                    find.jump.set(true);
                    cx.notify();
                }
            }
            _ => {}
        });
        window.focus(&input.focus_handle(cx), cx);
        self.find = Some(Find {
            input,
            last: String::new(),
            current: 0,
            total: Rc::default(),
            jump: Rc::default(),
            _events: events,
        });
        cx.notify();
    }

    /// Whether there was a field to close.
    pub fn end_find(&mut self, cx: &mut Context<Self>) -> bool {
        let was_open = self.find.take().is_some();
        if was_open {
            cx.notify();
        }
        was_open
    }

    fn find_next(&mut self, forward: bool, cx: &mut Context<Self>) {
        let Some(find) = &mut self.find else {
            return;
        };
        let total = find.total.get();
        if total > 0 {
            let step = if forward { 1 } else { total - 1 };
            find.current = (find.current + step) % total;
            find.jump.set(true);
            cx.notify();
        }
    }

    /// Built after the mail, which counts the places.
    pub(super) fn find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let find = self.find.as_ref()?;
        let total = find.total.get();
        let count = match () {
            () if find.needle(cx).is_empty() => String::new(),
            () if total == 0 => t("Not found").into(),
            () => format!("{}/{total}", find.current.min(total - 1) + 1),
        };
        let close = icon_button("close-find", IconName::Close, t("Close"))
            .small()
            .text_color(look.ink_secondary)
            .rounded(concentric(ROUND, EDGE))
            .on_click(cx.listener(|this, _, _, cx| {
                this.end_find(cx);
            }));
        let card = h_flex()
            .id("find")
            .debug_selector(|| "find".into())
            .role(Role::Group)
            .aria_label(t("Find in this mail"))
            .occlude()
            .p(px(EDGE))
            .gap_2()
            .rounded(px(ROUND))
            .bg(look.canvas)
            .border_1()
            .border_color(look.hairline)
            .shadow(vec![BoxShadow {
                color: look.ink.opacity(0.14),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            }])
            .text_size(look.text())
            .child(
                div()
                    .w(look.size(200.0))
                    .child(Input::new(&find.input).appearance(false)),
            )
            .child(
                div()
                    .id("found")
                    .role(Role::Status)
                    .aria_label(count.clone())
                    .text_color(look.ink_secondary)
                    .child(count),
            )
            .child(close);
        let place = div().absolute().top(look.size(BAR)).right_3();
        Some(place.child(card).into_any_element())
    }
}
