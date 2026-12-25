use std::sync::Arc;

use barre_core::mime::{Link, LinkWarning, PageLetter, PageLine, PageLink, Place};
use barre_core::protocol::Command;
use gpui::{Modifiers, MouseButton, MouseDownEvent, TestAppContext, point};
use gpui_base::TextSelection;
use gpui_component::WindowExt;

use super::tests::{change, click, open_row};
use crate::composer::tests::composer;
use crate::demo::DemoState;
use crate::model::{Design, Sheet};
use crate::shell::tests::open;

pub fn sheet(warning: Option<LinkWarning>) -> Sheet {
    let pixels = image::RgbaImage::new(300, 100);
    let tile = gpui::RenderImage::new(vec![image::Frame::new(pixels)]);
    Sheet {
        tiles: vec![Arc::new(tile)],
        width: 600.0,
        height: 200.0,
        links: vec![PageLink {
            places: vec![Place {
                x: 300.0,
                y: 100.0,
                width: 300.0,
                height: 100.0,
            }],
            text: "Shop".into(),
            link: Link {
                url: "https://example.com/".into(),
                host: "example.com".into(),
                warning,
            },
        }],
        lines: Arc::new([
            line("Two words", 0.0, 20.0),
            line("below", 0.0, 60.0),
            line("Shop", 320.0, 120.0),
        ]),
        incomplete: true,
    }
}

/// Every letter is 20 wide.
fn line(text: &str, left: f32, top: f32) -> PageLine {
    let letters = (0..text.len()).map(|place| PageLetter {
        bytes: 1,
        left: left + 20.0 * place as f32,
        right: left + 20.0 * place as f32 + 20.0,
    });
    PageLine {
        text: text.into(),
        top,
        height: 30.0,
        letters: letters.collect(),
        goes_on: false,
    }
}

#[gpui::test]
fn the_text_of_a_page_is_marked_and_copied(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    change(&shell, cx, |model| model.add_page(id, Some(sheet(None))));
    let page = cx.debug_bounds("page").unwrap();
    let at = |x: f32, y: f32| {
        let zoom = page.size.width / 600.0;
        page.origin + point(zoom * x, zoom * y)
    };
    let copied = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        cx.simulate_keystrokes("ctrl-c");
        cx.read_from_clipboard().and_then(|item| item.text())
    };
    let none = Modifiers::default();
    cx.simulate_mouse_down(at(82.0, 30.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(90.0, 70.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(62.0, 75.0), MouseButton::Left, none);
    cx.simulate_mouse_up(at(62.0, 75.0), MouseButton::Left, none);
    assert_eq!(copied(cx).as_deref(), Some("words\nbel"));

    // Two clicks mark a word.
    let press = |click_count| MouseDownEvent {
        button: MouseButton::Left,
        position: at(100.0, 30.0),
        modifiers: none,
        click_count,
        first_mouse: false,
    };
    for count in [1, 2] {
        cx.simulate_event(press(count));
        cx.simulate_mouse_up(at(100.0, 30.0), MouseButton::Left, none);
    }
    assert_eq!(copied(cx).as_deref(), Some("words"));

    // A drag over the text of a link does not open it.
    cx.simulate_mouse_down(at(322.0, 135.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(340.0, 135.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(382.0, 135.0), MouseButton::Left, none);
    cx.simulate_mouse_up(at(382.0, 135.0), MouseButton::Left, none);
    assert_eq!(copied(cx).as_deref(), Some("Sho"));
    assert_eq!(cx.opened_url(), None);
    cx.simulate_click(at(340.0, 135.0), none);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));

    // The lock takes all of it away.
    let reader = shell.read_with(cx, |shell, _| shell.reader().clone());
    assert!(reader.read_with(cx, |reader, _| reader.page_text.is_some()));
    shell.read_with(cx, |shell, cx| {
        shell.model().read(cx).send(Command::Lock);
    });
    cx.run_until_parked();
    assert!(reader.read_with(cx, |reader, _| reader.page_text.is_none()));
    assert!(!cx.update(TextSelection::has_selection));
}

#[gpui::test]
fn a_link_lies_where_the_page_shows_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    change(&shell, cx, |model| model.add_page(id, Some(sheet(None))));
    let page = cx.debug_bounds("page").unwrap();
    let link = cx.debug_bounds("page-link").unwrap();
    let share = page.size.height / page.size.width;
    assert!((share - 1.0 / 3.0).abs() < 0.01, "{page:?}");
    assert!((link.origin - page.center()).magnitude() < 2.0);
    assert!(cx.debug_bounds("load-images").is_some());
    click("page-link", cx);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));
}

#[gpui::test]
fn a_suspicious_link_on_a_page_asks_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    let page = sheet(Some(LinkWarning::TextNamesOtherHost));
    change(&shell, cx, |model| model.add_page(id, Some(page)));
    click("page-link", cx);
    assert_eq!(cx.opened_url(), None);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui::test]
fn a_page_gives_way_to_text_and_leaves_with_its_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject == "Train tickets");
    change(&shell, cx, |model| model.add_page(id, Some(sheet(None))));
    change(&shell, cx, |model| model.as_text = true);
    assert!(cx.debug_bounds("page").is_none());
    change(&shell, cx, |model| {
        model.close();
        assert!(matches!(model.design, Design::None) && !model.as_text);
        assert_eq!(model.take_unused_pictures().len(), 1);
        // The answer for a message that is closed.
        model.add_page(id, Some(sheet(None)));
        assert_eq!(model.take_unused_pictures().len(), 1);
    });
}

/// Nobody may get a second page, or one that lies below.
#[gpui::test]
fn a_click_on_two_links_reaches_only_the_upper_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    let mut page = sheet(Some(LinkWarning::TextNamesOtherHost));
    let mut upper = page.links[0].clone();
    upper.link.warning = None;
    page.links.push(upper);
    change(&shell, cx, |model| model.add_page(id, Some(page)));
    click("page-link", cx);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
}

/// Its text can hold more than its picture shows, and an answer would send that.
#[gpui::test]
fn an_answer_to_a_drawn_mail_shows_what_it_quotes(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject == "Train tickets");
    change(&shell, cx, |model| model.add_page(id, Some(sheet(None))));
    cx.simulate_keystrokes("r");
    cx.simulate_input("Aisle");
    let composer = composer(&shell, cx).unwrap();
    let shown = composer.read_with(cx, |composer, cx| composer.shown_text(cx));
    assert!(
        shown.starts_with("Aisle") && shown.contains("> The tickets"),
        "{shown}"
    );
    assert!(cx.debug_bounds("original").is_none());
}

/// The picture comes a moment after the text.
#[gpui::test]
fn an_early_answer_shows_what_it_quotes_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    change(&shell, cx, |model| model.design = Design::Coming);
    cx.simulate_keystrokes("r");
    let composer = composer(&shell, cx).unwrap();
    let shown = composer.read_with(cx, |composer, cx| composer.shown_text(cx));
    assert!(shown.contains("> The tickets"), "{shown}");
}
