use gpui::{
    Context, Modifiers, Render, ScrollDelta, StatefulInteractiveElement, TestAppContext,
    VisualTestContext, size,
};

use super::*;
use crate::theme::{self, Mode};

struct Page(ScrollHandle);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("page")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.0)
                    .child(div().h(px(3000.0))),
            )
            .child(glide("glide", &self.0))
    }
}

fn page(cx: &mut TestAppContext) -> (ScrollHandle, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        theme::apply(Mode::Light, &Default::default(), 1.0, None, cx);
    });
    let handle = ScrollHandle::new();
    let given = handle.clone();
    let (_, cx) = cx.add_window_view(|_, _| Page(given));
    cx.simulate_resize(size(px(400.0), px(500.0)));
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    (handle, cx)
}

fn wheel(lines: f32, cx: &mut VisualTestContext) {
    cx.simulate_event(ScrollEvent {
        position: point(px(100.0), px(100.0)),
        delta: ScrollDelta::Lines(point(0.0, lines)),
        ..Default::default()
    });
}

fn frames(count: usize, cx: &mut VisualTestContext) {
    for _ in 0..count {
        std::thread::sleep(std::time::Duration::from_millis(8));
        cx.update(|window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        });
    }
}

#[gpui::test]
fn notches_of_the_wheel_add_up(cx: &mut TestAppContext) {
    let (handle, cx) = page(cx);
    wheel(-3.0, cx);
    frames(80, cx);
    let end = handle.offset().y;
    assert!(end < px(-30.0), "{end:?}");
    // Two at once go twice as far.
    wheel(-3.0, cx);
    wheel(-3.0, cx);
    frames(80, cx);
    assert_eq!(handle.offset().y, end * 3.0);
}

#[gpui::test]
fn it_stops_at_the_edge_and_gives_way_to_others(cx: &mut TestAppContext) {
    let (handle, cx) = page(cx);
    wheel(500.0, cx);
    frames(3, cx);
    assert_eq!(handle.offset().y, px(0.0));
    wheel(-10.0, cx);
    frames(2, cx);
    handle.set_offset(point(px(0.0), px(-1500.0)));
    frames(20, cx);
    assert_eq!(handle.offset().y, px(-1500.0));
}

#[gpui::test]
fn with_reduced_motion_the_page_jumps(cx: &mut TestAppContext) {
    let (handle, cx) = page(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    wheel(-3.0, cx);
    let at = handle.offset().y;
    assert!(at < px(-30.0));
    frames(5, cx);
    assert_eq!(handle.offset().y, at);
}

#[gpui::test]
fn a_press_on_the_wheel_lets_the_page_follow(cx: &mut TestAppContext) {
    let (handle, cx) = page(cx);
    let none = Modifiers::default();
    let start = point(px(100.0), px(100.0));
    let middle = MouseButton::Middle;
    cx.simulate_mouse_down(start, middle, none);
    cx.simulate_mouse_up(start, middle, none);
    frames(3, cx);
    assert!(cx.debug_bounds("pull").is_some());
    assert_eq!(handle.offset().y, px(0.0));
    let down = point(px(100.0), px(300.0));
    cx.simulate_mouse_move(down, None, none);
    frames(10, cx);
    let far = handle.offset().y;
    assert!(far < px(-20.0), "{far:?}");
    // The next click only ends it.
    cx.simulate_mouse_down(down, MouseButton::Left, none);
    cx.simulate_mouse_up(down, MouseButton::Left, none);
    let end = handle.offset().y;
    frames(5, cx);
    assert_eq!(handle.offset().y, end);
    assert!(cx.debug_bounds("pull").is_none());
}

#[gpui::test]
fn holding_the_wheel_ends_with_letting_go(cx: &mut TestAppContext) {
    let (handle, cx) = page(cx);
    let none = Modifiers::default();
    let (start, down) = (point(px(100.0), px(100.0)), point(px(100.0), px(250.0)));
    cx.simulate_mouse_down(start, MouseButton::Middle, none);
    cx.simulate_mouse_move(down, Some(MouseButton::Middle), none);
    frames(5, cx);
    cx.simulate_mouse_up(down, MouseButton::Middle, none);
    let end = handle.offset().y;
    assert!(end < px(0.0));
    frames(5, cx);
    assert_eq!(handle.offset().y, end);
}

#[test]
fn the_way_slows_down_and_ends_exactly_at_its_goal() {
    let mut way = Way::default();
    assert!(way.push(-100.0, 0.0, 3000.0));
    let mut at = 0.0;
    let mut steps = Vec::new();
    while let Some(next) = way.next(at, 3000.0, 1.0 / 60.0) {
        steps.push(at - next);
        at = next;
    }
    assert_eq!(at, -100.0);
    // About half a second, and never more than a quarter of the way at once.
    assert!((15..40).contains(&steps.len()), "{}", steps.len());
    assert!(steps[0] > steps[5] && steps.iter().all(|step| *step < 25.0));
}

#[test]
fn the_page_is_faster_the_farther_the_pointer_is() {
    let speed = |far: f32| {
        let from = point(px(0.0), px(100.0));
        Pull {
            from,
            to: from + point(px(0.0), px(far)),
        }
        .speed()
    };
    assert_eq!((speed(0.0), speed(10.0)), (0.0, 0.0));
    assert!(speed(40.0) > 0.0 && speed(200.0) > 5.0 * speed(40.0));
    assert_eq!(speed(-80.0), -speed(80.0));
}
