use gpui::{Entity, TestAppContext};
use gpui_component::WindowExt;

use super::*;
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn view(shell: &Entity<Shell>, cx: &gpui::VisualTestContext) -> View {
    shell.read_with(cx, |shell, cx| shell.model().read(cx).view.clone())
}

#[gpui::test]
fn a_word_finds_mail_and_enter_opens_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-k");
    cx.simulate_input("invoice");
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
    shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        let opened = model.opened.as_ref().unwrap();
        assert_eq!(opened.message.headers.subject, "Invoice 2041");
        // The list behind it did not change.
        assert_eq!(model.view, View::AllInboxes);
    });
}

#[gpui::test]
fn the_shell_runs_an_action_from_the_search(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-k");
    // No mail has this word, so the way to the full search comes first.
    cx.simulate_input("settings");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert!(shell.read_with(cx, |shell, _| shell.settings().is_some()));
    cx.simulate_keystrokes("escape");
    assert!(shell.read_with(cx, |shell, _| shell.settings().is_none()));
    assert_eq!(view(&shell, cx), View::AllInboxes);
}

#[gpui::test]
fn only_what_is_possible_is_offered(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let names = |cx: &mut gpui::VisualTestContext| {
        let model = model.clone();
        let search = cx.update(|window, cx| cx.new(|cx| CommandSearch::new(model, window, cx)));
        search.read_with(cx, |search, _| {
            let all = search.groups.iter().flat_map(|(_, found)| found);
            all.map(|found| found.text.to_string()).collect::<Vec<_>>()
        })
    };
    assert!(!names(cx).contains(&"Reply".to_owned()));
    model.update(cx, |model, _| {
        let id = model.rows[0].id;
        model.open(id);
    });
    assert!(names(cx).contains(&"Reply".to_owned()));
}

#[gpui::test]
fn the_links_of_the_open_message_can_be_opened_by_keyboard(cx: &mut TestAppContext) {
    use barre_core::mime::{Block, Link, LinkWarning, Span};
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    let link = |url: &str, host: &str, warning| Link {
        url: url.into(),
        host: host.into(),
        warning,
    };
    let spans = [
        (
            "roadmap",
            link("https://example.com/plan", "example.com", None),
        ),
        (
            "my bank",
            link("https://1.2.3.4/", "1.2.3.4", Some(LinkWarning::IpAddress)),
        ),
    ];
    let spans = spans.map(|(text, link)| Span {
        link: Some(link),
        ..Span::plain(text)
    });
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, _| {
            let mut opened = (**model.opened.as_ref().unwrap()).clone();
            // Links count wherever they are.
            opened.message.body = vec![Block::Quote(vec![Block::Paragraph(spans.to_vec())])];
            model.opened = Some(std::rc::Rc::new(opened));
        });
    });
    cx.simulate_keystrokes("ctrl-k");
    cx.simulate_input("roadmap");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/plan"));

    // A suspicious one asks first, as with a click.
    cx.simulate_keystrokes("ctrl-k");
    cx.simulate_input("my bank");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/plan"));
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
}

#[gpui::test]
fn the_open_mail_moves_to_a_folder_by_its_name(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let id = model.read_with(cx, |model, _| model.rows[0].id);
    model.update(cx, |model, _| model.open(id));
    cx.run_until_parked();
    cx.simulate_keystrokes("ctrl-k");
    cx.simulate_input("move to archive");
    cx.run_until_parked();
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        assert!(model.rows.iter().all(|row| row.id != id));
    });
}
