//! Keeps a submenu open while the pointer is on its way to it. A straight line from a
//! line of the menu to an entry far down crosses other lines, and each of them would
//! close it. It also lifts the submenu off the menu, which the library does too faintly.

use std::time::Duration;

use crate::theme::ActiveLook;
use gpui::{
    App, Bounds, DispatchPhase, Entity, Global, IntoElement, MouseMoveEvent, Pixels, Point, Styled,
    Task, Window, canvas, div, point, px,
};
use gpui::{InteractiveElement, ParentElement, deferred};

/// A pointer that rests is not on its way any more.
const PATIENCE: Duration = Duration::from_millis(300);
/// How far past the corners of the submenu the line may point.
const SLACK: f32 = 24.0;

/// Where the lines of the open submenu were painted in the last frame.
#[derive(Default)]
struct Submenu {
    painted: Option<Bounds<Pixels>>,
    /// What the menu has drawn its own things for.
    known: Option<Bounds<Pixels>>,
}

impl Global for Submenu {}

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
}

/// The shield between the pointer and the submenu, if `now` is on the way from `last`
/// to it.
fn shield(
    last: Point<Pixels>,
    now: Point<Pixels>,
    submenu: Bounds<Pixels>,
) -> Option<Bounds<Pixels>> {
    let right = submenu.left() >= last.x;
    let near = if right {
        submenu.left()
    } else {
        submenu.right()
    };
    let towards = if right {
        now.x > last.x
    } else {
        now.x < last.x
    };
    if !towards || submenu.contains(&now) {
        return None;
    }
    let top = point(near, submenu.top() - px(SLACK));
    let bottom = point(near, submenu.bottom() + px(SLACK));
    let side = |a: Point<Pixels>, b: Point<Pixels>| {
        (now.x - b.x).as_f32() * (a.y - b.y).as_f32()
            - (a.x - b.x).as_f32() * (now.y - b.y).as_f32()
    };
    let sides = [side(last, top), side(top, bottom), side(bottom, last)];
    if sides.iter().any(|one| *one < 0.0) && sides.iter().any(|one| *one > 0.0) {
        return None;
    }
    let back = if right { -px(SLACK) } else { px(SLACK) };
    let from = point(now.x + back, now.y.min(submenu.top()) - px(SLACK));
    let to = point(near, now.y.max(submenu.bottom()) + px(SLACK));
    Some(Bounds::from_corners(
        point(from.x.min(to.x), from.y),
        point(from.x.max(to.x), to.y),
    ))
}

impl Aim {
    fn moved(aim: &Entity<Aim>, now: Point<Pixels>, window: &mut Window, cx: &mut App) {
        aim.update(cx, |aim, cx| {
            let next = aim.submenu.and_then(|menu| shield(aim.last, now, menu));
            aim.last = now;
            aim.rest = next.is_some().then(|| {
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(PATIENCE).await;
                    // Fails only when the menu is gone.
                    let _ = this.update(cx, |this: &mut Aim, cx| {
                        this.shield = None;
                        cx.notify();
                    });
                })
            });
            if aim.shield != next {
                aim.shield = next;
                window.refresh();
            }
        });
    }
}

/// Drawn with an open menu.
pub fn aim() -> impl IntoElement {
    AimAt
}

#[derive(gpui::IntoElement)]
struct AimAt;

impl gpui::RenderOnce for AimAt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let aim = window.use_keyed_state("aim", cx, |_, _| Aim::default());
        let (shielded, submenu) = {
            let aim = aim.read(cx);
            (aim.shield, aim.submenu)
        };
        let lift = cx.look().lift();
        // Below the submenu, which the library draws above everything of the menu.
        let under = submenu.map(|lines| {
            let menu = Bounds::from_corners(
                point(lines.left() - px(12.0), lines.top() - px(4.0)),
                point(lines.right() + px(12.0), lines.bottom() + px(4.0)),
            );
            let under = div()
                .w(menu.size.width)
                .h(menu.size.height)
                .rounded(px(12.0))
                .shadow(lift);
            deferred(gpui::anchored().position(menu.origin).child(under))
                .with_priority(gpui_base::layer_priority(gpui_base::POPUP_PRIORITY))
        });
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
                let aim = aim.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture {
                        Aim::moved(&aim, event.position, window, cx);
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

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::shield;

    fn at(x: f32, y: f32) -> gpui::Point<gpui::Pixels> {
        point(px(x), px(y))
    }

    #[test]
    fn a_line_to_the_submenu_is_shielded_and_others_are_not() {
        let right = Bounds::new(at(200.0, 100.0), size(px(100.0), px(200.0)));
        // Down and to the right, towards the last entry.
        assert!(shield(at(100.0, 110.0), at(120.0, 135.0), right).is_some());
        // Straight down to the next line of the menu.
        assert!(shield(at(100.0, 110.0), at(101.0, 160.0), right).is_none());
        // Away from it.
        assert!(shield(at(100.0, 110.0), at(80.0, 110.0), right).is_none());
        // Arrived.
        assert!(shield(at(190.0, 150.0), at(220.0, 150.0), right).is_none());

        let left = Bounds::new(at(0.0, 100.0), size(px(100.0), px(200.0)));
        assert!(shield(at(200.0, 110.0), at(180.0, 135.0), left).is_some());
        assert!(shield(at(200.0, 110.0), at(220.0, 135.0), left).is_none());
    }
}
