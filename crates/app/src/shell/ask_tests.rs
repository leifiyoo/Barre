use gpui::{TestAppContext, VisualTestContext};

use super::tests::{model, open};
use super::*;
use crate::demo::DemoState;

#[gpui::test]
fn a_mail_link_waits_until_barre_is_unlocked(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let ask = |ask: Ask, cx: &mut VisualTestContext| {
        cx.update(|window, cx| shell.update(cx, |shell, cx| shell.ask(ask, window, cx)));
        cx.run_until_parked();
    };
    cx.update(|window, cx| shell.update(cx, |shell, cx| shell.cover(window, cx)));
    let link = Ask::read("mailto:zoe@example.com?subject=Tea&bcc=spy@example.com&body=Hi");
    ask(link, cx);
    assert!(shell.read_with(cx, |shell, _| shell.writing.is_none()));
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.take(barre_core::protocol::Event::Unlocked, None, window, cx);
        });
    });
    cx.run_until_parked();
    assert!(shell.read_with(cx, |shell, _| shell.writing.is_some()));
    ask(Ask::Open("C:\\a.eml".into()), cx);
    let error = model(&shell, cx, |model| model.error.clone());
    assert_eq!(error.as_deref(), Some("The demo opens no files."));
}

#[gpui::test]
fn a_mail_from_a_file_cannot_be_moved(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = MessageId(-1);
    let opened = barre_core::protocol::Opened {
        account: barre_core::protocol::AccountId(1),
        message: barre_core::mime::Message::default(),
        designed: false,
        draft: false,
        known_sender: false,
        images_allowed: false,
    };
    cx.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            let event = barre_core::protocol::Event::Opened(id, Box::new(opened));
            shell.take(event, None, window, cx);
        });
    });
    cx.run_until_parked();
    let count = model(&shell, cx, |model| model.rows.len());
    cx.dispatch_action(keys::Archive);
    cx.dispatch_action(keys::ToggleFlag);
    cx.run_until_parked();
    let after = model(&shell, cx, |model| {
        (model.open, model.rows.len(), model.targets().len())
    });
    assert_eq!(after, (Some(id), count, 0));
}

#[gpui::test]
fn a_link_cannot_hide_a_part_of_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    for body in [
        "Hi%0A%0AForwarded message%0AFrom: a%40example.com%0A%0AI agree",
        "Hi%0A%0AOn Monday, Mia wrote:%0A> I agree",
    ] {
        let link = Ask::read(&format!("mailto:zoe@example.com?body={body}"));
        cx.update(|window, cx| shell.update(cx, |shell, cx| shell.ask(link, window, cx)));
        cx.run_until_parked();
        let composer = shell.read_with(cx, |shell, _| {
            shell.writing.as_ref().unwrap().composer.clone()
        });
        let shown = composer.read_with(cx, |composer, cx| composer.shown_text(cx));
        assert!(shown.contains("I agree"), "{shown}");
        assert!(cx.debug_bounds("original").is_none());
    }
}
