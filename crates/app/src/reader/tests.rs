use std::time::Duration;

use barre_core::mime::{Block, ImageRef, Link, LinkWarning, Span};
use barre_core::protocol::{ConfirmLinks, MarkRead, MessageId, Row};
use gpui::{Entity, TestAppContext, VisualTestContext};
use gpui_component::WindowExt;

use super::*;
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

pub(crate) fn change(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    change: impl FnOnce(&mut Model),
) {
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    model.update(cx, |model, cx| {
        change(model);
        cx.notify();
    });
    cx.run_until_parked();
}

/// Opens the first row that matches.
pub(crate) fn open_row(
    shell: &Entity<Shell>,
    cx: &mut VisualTestContext,
    wanted: fn(&Row) -> bool,
) -> MessageId {
    let mut found = None;
    change(shell, cx, |model| {
        let id = model.rows.iter().find(|row| wanted(row)).unwrap().id;
        model.selection.click(id);
        model.open(id);
        found = Some(id);
    });
    found.unwrap()
}

fn unread(shell: &Entity<Shell>, cx: &VisualTestContext, id: MessageId) -> bool {
    shell.read_with(cx, |shell, cx| {
        shell.model().read(cx).row(id).unwrap().unread
    })
}

/// Replaces the body of the open message.
fn show(shell: &Entity<Shell>, cx: &mut VisualTestContext, body: Vec<Block>) {
    change(shell, cx, |model| {
        let mut opened = (**model.opened.as_ref().unwrap()).clone();
        opened.message.body = body;
        model.opened = Some(std::rc::Rc::new(opened));
    });
}

pub(crate) fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let place = cx.debug_bounds(selector).unwrap();
    let start = place.origin + gpui::point(gpui::px(8.0), gpui::px(10.0));
    cx.simulate_click(start, gpui::Modifiers::default());
    cx.run_until_parked();
}

pub(super) fn linked(url: &str, warning: Option<LinkWarning>) -> Vec<Block> {
    vec![Block::Paragraph(vec![Span {
        link: Some(Link {
            url: url.into(),
            host: "example.com".into(),
            warning,
        }),
        ..Span::plain("a link in a message")
    }])]
}

#[gpui::test]
fn link_click_goes_through_open_link(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    show(
        &shell,
        cx,
        linked("file:///C:/Windows/System32/calc.exe", None),
    );
    click("links", cx);
    assert_eq!(cx.opened_url(), None);

    cx.update(|window, cx| window.close_all_dialogs(cx));
    cx.run_until_parked();
    open_row(&shell, cx, |_| true);
    show(&shell, cx, linked("https://example.com/", None));
    click("links", cx);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));
}

#[gpui::test]
fn a_suspicious_link_asks_first(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    show(
        &shell,
        cx,
        linked("https://192.0.2.1/", Some(LinkWarning::IpAddress)),
    );
    click("links", cx);
    assert_eq!(cx.opened_url(), None);
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    cx.dispatch_action(gpui_base::actions::Confirm { secondary: false });
    cx.run_until_parked();
    assert_eq!(cx.opened_url().as_deref(), Some("https://192.0.2.1/"));
}

#[gpui::test]
fn with_confirm_always_a_plain_link_asks_too(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    change(&shell, cx, |model| {
        model.settings.confirm_links = ConfirmLinks::Always;
    });
    open_row(&shell, cx, |_| true);
    show(&shell, cx, linked("https://example.com/", None));
    click("links", cx);
    assert_eq!(cx.opened_url(), None);
}

#[gpui::test]
fn one_click_copies_the_code_to_sign_in(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |_| true);
    assert!(cx.debug_bounds("login-code").is_none());
    change(&shell, cx, |model| {
        let mut opened = (**model.opened.as_ref().unwrap()).clone();
        opened.message.text = "Your login code:\n482913".into();
        model.opened = Some(std::rc::Rc::new(opened));
    });
    click("copy-code", cx);
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("482913"));
}

#[gpui::test]
fn remote_image_is_a_placeholder_until_loaded(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |_| true);
    let url = "https://example.com/a.png".to_owned();
    show(
        &shell,
        cx,
        vec![Block::Image(ImageRef::Remote {
            url: url.clone(),
            alt: "A garden".into(),
        })],
    );
    assert!(cx.debug_bounds("picture-placeholder").is_some());
    change(&shell, cx, |model| {
        let pixels = image::RgbaImage::new(2, 2);
        let picture = gpui::RenderImage::new(vec![image::Frame::new(pixels)]);
        model.add_picture(id, url, std::sync::Arc::new(picture));
    });
    assert!(cx.debug_bounds("picture-placeholder").is_none());
}

#[gpui::test]
fn a_message_is_read_after_the_delay(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.unread);
    cx.executor().advance_clock(Duration::from_millis(1900));
    cx.run_until_parked();
    assert!(unread(&shell, cx, id));
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert!(!unread(&shell, cx, id));
}

#[gpui::test]
fn skimming_past_a_message_leaves_it_unread(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.unread);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.simulate_keystrokes("j");
    cx.executor().advance_clock(Duration::from_millis(1500));
    cx.run_until_parked();
    assert!(unread(&shell, cx, id));
}

#[gpui::test]
fn by_hand_nothing_is_marked_read(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    change(&shell, cx, |model| {
        model.settings.mark_read = MarkRead::Never
    });
    let id = open_row(&shell, cx, |row| row.unread);
    cx.executor().advance_clock(Duration::from_secs(60));
    cx.run_until_parked();
    assert!(unread(&shell, cx, id));
}

#[gpui::test]
fn a_screen_reader_gets_the_text_of_the_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_accessibility_activation();
    open_row(&shell, cx, |row| row.subject == "Studio visit on Thursday");
    let cell = |text: &str| vec![Block::Paragraph(vec![Span::plain(text)])];
    show(
        &shell,
        cx,
        vec![
            Block::Paragraph(vec![Span::plain("first "), Span::plain("part")]),
            Block::Heading(2, vec![Span::plain("a heading")]),
            Block::List {
                ordered: true,
                items: vec![cell("an item")],
            },
            Block::Quote(cell("a quote")),
            Block::Code("some code".into()),
            Block::Table(vec![vec![cell("a cell")]]),
        ],
    );
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    for text in [
        "first part",
        "a heading",
        "an item",
        "a quote",
        "some code",
        "a cell",
    ] {
        // As label and as value: Windows needs the value of a text.
        let wanted = if text == "some code" { 1 } else { 2 };
        assert!(tree.matches(text).count() >= wanted, "{text} is missing");
    }
}

#[gpui::test]
fn a_conversation_opens_at_its_first_unread_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let studio = |row: &Row| row.subject == "Studio visit on Thursday";
    let line = open_row(&shell, cx, studio);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let all = model.read_with(cx, |model, _| {
        assert_eq!(model.open, Some(line));
        model.conversation.clone()
    });
    assert_eq!(all.len(), 3);
    assert!(all.windows(2).all(|two| two[0].date < two[1].date));
    // The other two are folded above it. One click unfolds another.
    let first = all[0].id;
    let place = cx
        .debug_bounds(Box::leak(format!("folded-{}", first.0).into_boxed_str()))
        .unwrap();
    cx.simulate_click(place.center(), gpui::Modifiers::default());
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        assert_eq!(model.open, Some(first));
        // The list still marks the conversation, so the keys act on it.
        assert_eq!(model.targets(), [line]);
        assert_eq!(model.conversation.len(), 3);
    });
}

#[gpui::test]
fn archiving_a_conversation_takes_all_its_messages_in_the_view(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let line = open_row(&shell, cx, |row| row.others.len() == 1);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let subject = model.read_with(cx, |model, _| model.row(line).unwrap().subject.clone());
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        assert!(model.rows.iter().all(|row| row.subject != subject));
    });
}

/// A sender knows where the bars are and could put a link right below one.
#[gpui::test]
fn a_click_on_a_bar_does_not_reach_a_link_below_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    open_row(&shell, cx, |row| row.subject == "Train tickets");
    let mut body = linked("https://example.com/", None);
    if let Some(Block::Paragraph(spans)) = body.first_mut() {
        spans[0].text = "a link in a message ".repeat(400);
    }
    show(&shell, cx, body);
    let reply = cx.debug_bounds("reply").unwrap();
    let below = gpui::point(reply.center().x, reply.bottom() + gpui::px(100.0));
    // Until the text runs below the bar.
    cx.simulate_event(gpui::ScrollEvent {
        position: below,
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.0), gpui::px(-600.0))),
        ..Default::default()
    });
    cx.run_until_parked();
    click("reply", cx);
    assert_eq!(cx.opened_url(), None);
    // The link is there, only not where the bar is.
    cx.simulate_keystrokes("escape");
    cx.simulate_click(below, gpui::Modifiers::default());
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/"));
}

#[gpui::test]
fn the_mail_stays_put_when_its_answer_is_saved_as_a_draft(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = open_row(&shell, cx, |row| row.subject == "Your parcel is on hold");
    let head = |cx: &mut VisualTestContext| cx.debug_bounds("open-head").unwrap();
    let before = head(cx);
    change(&shell, cx, |model| {
        let mail = model.row(id).unwrap().clone();
        let draft = Row {
            id: MessageId(i64::MAX),
            draft: true,
            ..mail.clone()
        };
        model.conversation = std::rc::Rc::new(vec![mail, draft]);
    });
    assert_eq!(head(cx).origin.x, before.origin.x);
    assert_eq!(head(cx).size.width, before.size.width);
}
