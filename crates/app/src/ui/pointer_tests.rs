use std::time::Duration;

use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

use crate::demo::DemoState;
use crate::reader::tests::{click, open_row};
use crate::shell::tests::open;

fn shown(name: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(name).is_some()
}

#[gpui::test]
fn a_right_click_in_a_text_field_opens_our_menu(cx: &mut TestAppContext) {
    let (_shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.dispatch_action(crate::keys::Write);
    cx.run_until_parked();
    let field = cx.debug_bounds("composer-subject").unwrap().center();
    cx.simulate_mouse_move(field, None, Modifiers::default());
    cx.simulate_mouse_down(field, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(field, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    assert!(shown("menu-pointer", cx));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!shown("menu-pointer", cx));
}

#[gpui::test]
fn a_submenu_closes_once_the_pointer_has_left(cx: &mut TestAppContext) {
    let (_shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    open_row(&_shell, cx, |row| row.subject == "Train tickets");
    click("dropdown-more", cx);
    // Down to the first line that opens a submenu, and into it.
    let open_submenu = (0..12).any(|_| {
        cx.simulate_keystrokes("down");
        cx.run_until_parked();
        cx.update(|_, cx| crate::ui::aim::painted_submenu(cx).is_some())
    });
    assert!(open_submenu);
    let lines = cx.update(|_, cx| crate::ui::aim::painted_submenu(cx).unwrap());
    cx.simulate_mouse_move(lines.center(), None, Modifiers::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| crate::ui::aim::painted_submenu(cx).is_some()));
    cx.simulate_mouse_move(point(px(5.0), px(5.0)), None, Modifiers::default());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert!(cx.update(|_, cx| crate::ui::aim::painted_submenu(cx).is_none()));
    // The menu itself stays.
    assert!(shown("menu-more", cx));
}
