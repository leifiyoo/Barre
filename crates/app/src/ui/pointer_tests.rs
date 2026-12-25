use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext};

use crate::demo::DemoState;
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
