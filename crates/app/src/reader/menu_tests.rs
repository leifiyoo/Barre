use barre_core::mime::Link;
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

use super::menu::{Pointed, Thing};
use super::tests::{change, open_row};
use crate::demo::DemoState;
use crate::shell::tests::open;

fn thing(url: &str) -> Thing {
    Thing::Link(Link {
        url: url.into(),
        host: "example.com".into(),
        warning: None,
    })
}

fn right_click(selector: &'static str, cx: &mut VisualTestContext) {
    let place = cx.debug_bounds(selector).unwrap().origin + point(px(20.0), px(12.0));
    cx.simulate_mouse_move(place, None, Modifiers::default());
    cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(place, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
}

#[test]
fn leaving_one_thing_does_not_forget_the_next() {
    let (pointed, one, two) = (Pointed::default(), thing("a:"), thing("b:"));
    pointed.hover(&one, true);
    pointed.hover(&two, true);
    pointed.hover(&one, false);
    assert_eq!(pointed.get(), Some(two.clone()));
    pointed.hover(&two, false);
    assert_eq!(pointed.get(), None);
}

/// The first entry of the menu is chosen with the keyboard.
#[gpui::test]
fn the_link_under_the_pointer_can_be_copied(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    change(&shell, cx, |model| {
        let opened = std::rc::Rc::make_mut(model.opened.as_mut().unwrap());
        opened.message.body = super::tests::linked("https://example.com/a", None);
    });
    right_click("links", cx);
    cx.simulate_keystrokes("down down enter");
    cx.run_until_parked();
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("https://example.com/a"));
}

#[gpui::test]
fn the_menu_of_the_sender_shows_all_their_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let address = model.read_with(cx, |model, _| {
        model.opened.as_ref().unwrap().message.headers.from[0]
            .email
            .clone()
    });
    right_click("sender", cx);
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        let wanted = barre_core::protocol::View::Search(format!("from:\"{address}\""));
        assert_eq!(model.view, wanted);
    });
}

#[gpui::test]
fn a_right_click_on_a_row_acts_on_that_row(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let first = open_row(&shell, cx, |_| true);
    let last = model.read_with(cx, |model, _| model.rows[4].id);
    right_click("row-4", cx);
    model.read_with(cx, |model, _| {
        assert!(model.selection.contains(last) && !model.selection.contains(first));
    });
    // Reply, Reply all, Forward, then what sets the read mark.
    let unread = model.read_with(cx, |model, _| model.rows[4].unread);
    cx.simulate_keystrokes("down down down down enter");
    cx.run_until_parked();
    model.read_with(cx, |model, _| assert_ne!(model.rows[4].unread, unread));
}

#[gpui::test]
fn a_right_click_keeps_marked_rows_together(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    change(&shell, cx, |model| {
        let ids: Vec<_> = model.rows.iter().take(5).map(|row| row.id).collect();
        model.selection.click(ids[0]);
        model.mark(ids[4], true);
    });
    right_click("row-4", cx);
    model.read_with(cx, |model, _| assert_eq!(model.selection.len(), 5));
}
