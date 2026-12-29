//! A menu that grows out of a point and shrinks back into it. That of the component
//! library is there at once and gone at once.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use barre_glass::{Bend, Spring};
use gpui::prelude::FluentBuilder;
use gpui::{
    Anchor, AnyElement, App, Bounds, Context, DismissEvent, Entity, Focusable, InteractiveElement,
    IntoElement, ParentElement, Pixels, Point, Styled, Subscription, Window, anchored, canvas,
    deferred, div, px,
};
use gpui_component::menu::PopupMenu;

use super::aim::aim;
use super::moving::{self, Still};
use crate::theme::ActiveLook;

/// The size that it grows from.
const SMALL: f32 = 0.85;
/// Response and damping. A menu is waited on, so it is there almost at once.
const IN: (f32, f32) = (0.14, 0.9);
const OUT: (f32, f32) = (0.1, 1.0);
/// Between the menu and the edges of the window.
const MARGIN: f32 = 8.0;

pub type Build = dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

pub struct Popup {
    /// Stays until it has shrunk. With what filled it, to close its submenu.
    menu: Option<(Entity<PopupMenu>, Rc<Build>, Subscription)>,
    /// Where it was painted.
    around: Rc<Cell<Bounds<Pixels>>>,
    pub open: bool,
    grown: Spring,
    last: Option<Instant>,
}

impl Default for Popup {
    fn default() -> Self {
        Self {
            menu: None,
            around: Rc::default(),
            open: false,
            grown: Spring::new(0.0, IN),
            last: None,
        }
    }
}

impl Popup {
    /// `before` has the focus of what the menu acts on: its actions go there.
    pub fn show<T: 'static>(
        popup: &mut Popup,
        build: &Rc<Build>,
        closed: fn(&mut T) -> &mut Popup,
        window: &mut Window,
        cx: &mut Context<T>,
    ) {
        let before = window.focused(cx);
        let kept = build.clone();
        let build = build.clone();
        let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
            // Where the letters are shortcuts, and where the focus goes back to.
            let menu = match before {
                Some(before) => menu.action_context(before),
                None => menu,
            };
            build(menu, window, cx)
        });
        if menu.read(cx).is_empty() {
            return;
        }
        let subscription = cx.subscribe(&menu, move |this, _, _: &DismissEvent, cx| {
            let popup = closed(this);
            popup.open = false;
            popup.grown.to_in(0.0, OUT);
            cx.notify();
        });
        window.focus(&menu.focus_handle(cx), cx);
        popup.menu = Some((menu, kept, subscription));
        popup.open = true;
        popup.last = None;
        popup.grown.jump(0.0);
        popup.grown.to_in(1.0, IN);
        cx.notify();
    }

    /// Gone at once, without shrinking.
    pub fn drop_menu(&mut self) {
        self.menu = None;
        self.open = false;
    }

    pub fn step(&mut self, window: &mut Window, cx: &App) {
        if cx.reduce_motion() {
            self.grown.jump(self.grown.target());
        } else {
            let now = Instant::now();
            let seconds = self
                .last
                .map_or(1.0 / 60.0, |last| (now - last).as_secs_f32())
                .min(0.05);
            let moving = self.grown.step(seconds, 0.002);
            self.last = moving.then_some(now);
            if moving {
                window.request_animation_frame();
            }
        }
        if !self.open && self.grown.value <= 0.01 {
            self.menu = None;
        }
    }

    /// The menu at `corner`, grown out of `from`. `name` is for tests.
    pub fn layer(
        &self,
        name: String,
        corner: Point<Pixels>,
        side: Anchor,
        from: Point<Pixels>,
        cx: &App,
    ) -> Option<AnyElement> {
        let (entity, build, _) = self.menu.as_ref()?;
        let look = *cx.look();
        let part = self.grown.value;
        let size = SMALL + (1.0 - SMALL) * part;
        let bend = Bend {
            scale: [size; 2],
            shift: [0.0; 2],
        };
        let [first, last] = moving::ends(bend, Still::Near(from));
        let open = self.open;
        let around = self.around.clone();
        let measure = canvas(|_, _, _| (), move |bounds, (), _, _| around.set(bounds))
            .absolute()
            .inset_0();
        let grown = div().relative().children(first).child(
            div()
                .relative()
                .opacity((2.0 * part).clamp(0.0, 1.0))
                // What the library draws has too faint an edge to tell it from the page.
                .rounded(px(12.0))
                .shadow(look.lift())
                .child(entity.clone())
                .child(measure)
                // A second click must not choose again on its way out.
                .when(!open, |menu| {
                    menu.child(div().absolute().inset_0().occlude())
                }),
        );
        let menu = deferred(
            anchored()
                .position(corner)
                .anchor(side)
                .snap_to_window_with_margin(px(MARGIN))
                .child(
                    div()
                        .debug_selector(move || name)
                        .child(grown.children(last)),
                ),
        )
        .with_priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY));
        Some(
            div()
                .child(menu)
                .when(open, |all| {
                    all.child(aim(entity.clone(), build.clone(), self.around.clone()))
                })
                .into_any_element(),
        )
    }
}
