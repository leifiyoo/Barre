//! Keeps a submenu open while the pointer is on its way to it. A straight line from a
//! line of the menu to an entry far down crosses other lines, and each of them would
//! close it. Once the pointer has left both, the submenu closes, which the library
//! never does. Without glass it also lifts the submenu off the menu.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_component::menu::PopupMenu;

use super::popup::Build;
use shield::shield;

mod shield;

use crate::theme::ActiveLook;
use gpui::{
    App, Bounds, DispatchPhase, Entity, Focusable, Global, IntoElement, MouseExitEvent,
    MouseMoveEvent, Pixels, Point, Styled, Task, Window, canvas, div, point, px,
};
use gpui::{InteractiveElement, ParentElement, deferred};

/// A pointer that rests is not on its way any more.
const PATIENCE: Duration = Duration::from_millis(300);
/// How long the pointer may stray before the submenu closes.
const STRAY: Duration = Duration::from_millis(250);

/// Where the lines of the open submenu were painted in the last frame.
#[derive(Default)]
struct Submenu {
    painted: Option<Bounds<Pixels>>,
    /// What the menu has drawn its own things for.
    known: Option<Bounds<Pixels>>,
}

impl Global for Submenu {}

/// Where the open submenu was in the frame before the last one.
#[cfg(test)]
pub fn painted_submenu(cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Submenu>().and_then(|submenu| submenu.known)
}

/// Goes on every line of a submenu.
pub fn in_submenu() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, (), window, cx: &mut App| {
            let submenu = cx.default_global::<Submenu>();
            let painted = &mut submenu.painted;
            *painted = Some(painted.map_or(bounds, |all| all.union(&bounds)));
            // It has just opened, or moved: the shadow has to follow.
            let known = |known: Bounds<Pixels>| known.contains(&bounds.center());
            if !submenu.known.is_some_and(known) {
                window.on_next_frame(|window, _| window.refresh());
            }
        },
    )
    .absolute()
    .size_full()
}

#[derive(Default)]
struct Aim {
    last: Point<Pixels>,
    submenu: Option<Bounds<Pixels>>,
    /// Takes the pointer from the lines below it.
    shield: Option<Bounds<Pixels>>,
    rest: Option<Task<()>>,
    /// Closes the submenu, unless the pointer comes back first.
    closing: Option<Task<()>>,
}

/// The menu that is open, to close its submenu.
#[derive(Clone)]
struct Open {
    menu: Entity<PopupMenu>,
    build: Rc<Build>,
    around: Rc<Cell<Bounds<Pixels>>>,
}

impl Open {
    /// The library has no way to close a submenu alone. Filling the menu anew does it.
    fn close_submenu(&self, window: &mut Window, cx: &mut App) {
        let build = self.build.clone();
        // It may be in the submenu, which goes away.
        window.focus(&self.menu.focus_handle(cx), cx);
        self.menu.update(cx, |menu, cx| {
            menu.rebuild(window, cx, |menu, window, cx| build(menu, window, cx));
        });
    }
}

/// The menu and its submenu, with the room around the lines of the latter.
fn around_lines(lines: Bounds<Pixels>) -> Bounds<Pixels> {
    Bounds::from_corners(
        point(lines.left() - px(12.0), lines.top() - px(4.0)),
        point(lines.right() + px(12.0), lines.bottom() + px(4.0)),
    )
}

impl Aim {
    fn moved(
        aim: &Entity<Aim>,
        now: Point<Pixels>,
        open: &Open,
        window: &mut Window,
        cx: &mut App,
    ) {
        aim.update(cx, |aim, cx| {
            let next = aim.submenu.and_then(|menu| shield(aim.last, now, menu));
            aim.last = now;
            let waiting = open.clone();
            aim.rest = next.is_some().then(|| {
                cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor().timer(PATIENCE).await;
                    // Fails only when the menu is gone.
                    let _ = this.update_in(cx, |this: &mut Aim, window, cx| {
                        this.shield = None;
                        this.watch_stray(&waiting, window, cx);
                        cx.notify();
                    });
                })
            });
            if aim.shield != next {
                aim.shield = next;
                window.refresh();
            }
            aim.watch_stray(open, window, cx);
        });
    }

    /// Whether the pointer is neither on the menu, nor on the submenu, nor on its
    /// way there.
    fn strays(&self, open: &Open) -> bool {
        self.shield.is_none()
            && !open.around.get().contains(&self.last)
            && self
                .submenu
                .is_some_and(|lines| !around_lines(lines).contains(&self.last))
    }

    fn watch_stray(&mut self, open: &Open, window: &mut Window, cx: &mut gpui::Context<Self>) {
        if !self.strays(open) {
            self.closing = None;
        } else if self.closing.is_none() {
            let open = open.clone();
            self.closing = Some(cx.spawn_in(window, async move |this, cx| {
                cx.background_executor().timer(STRAY).await;
                // Fails only when the menu is gone.
                let _ = this.update_in(cx, |this: &mut Aim, window, cx| {
                    this.closing = None;
                    if this.strays(&open) {
                        open.close_submenu(window, cx);
                        window.refresh();
                    }
                });
            }));
        }
    }
}

/// Drawn with an open menu.
pub fn aim(
    menu: Entity<PopupMenu>,
    build: Rc<Build>,
    around: Rc<Cell<Bounds<Pixels>>>,
) -> impl IntoElement {
    AimAt(Open {
        menu,
        build,
        around,
    })
}

#[derive(gpui::IntoElement)]
struct AimAt(Open);

impl gpui::RenderOnce for AimAt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let aim = window.use_keyed_state("aim", cx, |_, _| Aim::default());
        let (shielded, submenu) = {
            let aim = aim.read(cx);
            (aim.shield, aim.submenu)
        };
        let look = *cx.look();
        let lift = look.lift();
        // Below the submenu, which the library draws above everything of the menu.
        // Glass brings its own shadow.
        let under = submenu.filter(|_| look.glass.is_none()).map(|lines| {
            let menu = around_lines(lines);
            let under = div()
                .w(menu.size.width)
                .h(menu.size.height)
                .rounded(px(12.0))
                .shadow(lift);
            deferred(gpui::anchored().position(menu.origin).child(under))
                .with_priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
        });
        let open = self.0;
        let watch = canvas(
            |_, _, _| (),
            move |_, (), window, cx| {
                // Painted before the submenu, so this is that of the last frame.
                let lines = cx.default_global::<Submenu>();
                let submenu = lines.painted.take();
                lines.known = submenu;
                aim.update(cx, |aim, _| {
                    if aim.submenu != submenu {
                        aim.submenu = submenu;
                        // Painting cannot ask to be painted again.
                        window.on_next_frame(|window, _| window.refresh());
                    }
                });
                let (moved, on) = (aim.clone(), open.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        Aim::moved(&moved, event.position, &on, window, cx);
                    }
                });
                // Out of the window is away from the menu, wherever it was left.
                window.on_mouse_event(move |_: &MouseExitEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let gone = point(px(-1000.0), px(-1000.0));
                        Aim::moved(&aim, gone, &open, window, cx);
                    }
                });
            },
        )
        .absolute();
        div()
            .child(watch)
            .children(under)
            .children(shielded.map(|at| {
                let shield = div()
                    .id("submenu-shield")
                    .absolute()
                    .w(at.size.width)
                    .h(at.size.height)
                    .occlude();
                deferred(gpui::anchored().position(at.origin).child(shield))
                    .with_priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
            }))
    }
}
