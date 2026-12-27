//! What was written is still there when a draft is opened again.

use barre_core::mime::{Address, DraftFile};
use barre_core::protocol::{MessageId, Row, View};
use gpui::{Entity, TestAppContext, VisualTestContext};
use gpui_base::actions::Confirm;

use super::Composer;
use super::tests::{composer, drafts};
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

/// Opens the draft with this subject, wherever it is.
fn open_draft(shell: &Entity<Shell>, cx: &mut VisualTestContext, subject: &str) -> MessageId {
    drafts(shell, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let id = model.update(cx, |model, cx| {
        let wanted = |row: &&Row| row.subject == subject;
        let id = model.rows.iter().find(wanted).expect("a draft").id;
        model.open(id);
        cx.notify();
        id
    });
    cx.run_until_parked();
    id
}

fn edit(shell: &Entity<Shell>, cx: &mut VisualTestContext, subject: &str) -> Entity<Composer> {
    open_draft(shell, cx, subject);
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    composer(shell, cx).expect("the draft is being written")
}

fn new_draft(cx: &mut VisualTestContext, to: &str) {
    cx.simulate_keystrokes("c");
    cx.simulate_input(to);
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("Later");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
}

fn file(name: &str) -> DraftFile {
    DraftFile {
        name: name.into(),
        mime: "text/plain".into(),
        bytes: vec![0; 3],
    }
}

#[gpui::test]
fn an_unfinished_recipient_is_kept(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    new_draft(cx, "ada@example.com, Mia <mia@exam");
    let again = edit(&shell, cx, "Later");
    let to = again.read_with(cx, |composer, cx| composer.to.read(cx).value());
    assert_eq!(to, "ada@example.com, Mia <mia@exam");
    // It is still not good enough to send.
    again.update(cx, |composer, cx| composer.send(cx));
    let error = again.read_with(cx, |composer, _| composer.error.clone());
    assert_eq!(
        error.as_deref(),
        Some("\"Mia <mia@exam\" is not a mail address.")
    );
}

#[gpui::test]
fn a_draft_that_was_continued_opens_with_the_new_text(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    new_draft(cx, "ada@example.com");
    edit(&shell, cx, "Later");
    cx.simulate_input("Second thought");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // The old version is gone, so it must not stay on screen.
    assert!(shell.read_with(cx, |shell, cx| shell.model().read(cx).open.is_none()));
    let again = edit(&shell, cx, "Later");
    let text = again.read_with(cx, |composer, cx| composer.text.read(cx).value());
    assert!(text.contains("Second thought"), "{text}");
}

#[gpui::test]
fn another_sender_or_file_is_a_change(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let changes: [fn(&mut Composer); 2] = [
        |composer| composer.from = composer.own[1].clone(),
        |composer| {
            composer.remove_file(0);
            composer.files.push(file("b.txt"));
        },
    ];
    for change in changes {
        cx.simulate_keystrokes("c");
        let new = composer(&shell, cx).unwrap();
        let changed = new.update(cx, |composer, cx| {
            composer.files.push(file("a.txt"));
            composer.before = composer.values(cx);
            assert!(!composer.is_changed(cx));
            change(composer);
            composer.is_changed(cx)
        });
        assert!(changed);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
    }
}

#[gpui::test]
fn files_that_are_still_read_are_not_left_out(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, name).unwrap();
        path
    };
    let (one, two) = (path("one.txt"), path("two.txt"));
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    let new = composer(&shell, cx).unwrap();
    new.update(cx, |composer, cx| {
        composer.attach(vec![one], cx);
        // A second choice does not stop the first.
        composer.attach(vec![two], cx);
        composer.send(cx);
        assert_eq!(
            composer.error.as_deref(),
            Some("The files are still being attached. Send again in a moment.")
        );
    });
    cx.run_until_parked();
    new.read_with(cx, |composer, _| {
        let names: Vec<_> = composer.files.iter().map(|file| &file.name).collect();
        assert_eq!(names, ["one.txt", "two.txt"]);
        assert_eq!(composer.error, None);
    });
}

#[gpui::test]
fn closing_while_files_are_read_says_that_they_are_missing(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c");
    let new = composer(&shell, cx).unwrap();
    new.update(cx, |composer, cx| {
        composer.attach(vec!["a.txt".into()], cx);
        composer.close(cx);
    });
    let error = shell.read_with(cx, |shell, cx| shell.model().read(cx).error.clone());
    assert_eq!(
        error.as_deref(),
        Some("You closed the mail before its files were attached. The draft does not have them.")
    );
}

#[gpui::test]
fn a_draft_opened_from_another_view_is_continued(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    new_draft(cx, "ada@example.com");
    let id = open_draft(&shell, cx, "Later");
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    model.update(cx, |model, cx| {
        model.show(View::AllInboxes);
        model.open(id);
        cx.notify();
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    let again = composer(&shell, cx).unwrap();
    again.read_with(cx, |composer, cx| {
        assert_eq!(composer.to.read(cx).value(), "ada@example.com");
        assert_eq!(composer.start.mail.replaces, Some(id));
    });
}

#[test]
fn an_address_is_written_only_once() {
    let person = |email: &str| Address {
        name: None,
        email: email.into(),
    };
    let all = [person("a@x.com"), person("Mia <mia@exam")];
    assert_eq!(super::format_recipients(&all), "a@x.com, Mia <mia@exam");
}

#[gpui::test]
fn a_new_mail_starts_from_the_default_account(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let gmail = shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, _| {
            let gmail = model.accounts[1].clone();
            model.settings.default_account = Some(gmail.id);
            gmail.address
        })
    });
    cx.simulate_keystrokes("c");
    let new = composer(&shell, cx).unwrap();
    let from = new.read_with(cx, |composer, _| composer.from.email.clone());
    assert_eq!(from, gmail);
}

#[gpui::test]
fn a_discarded_draft_is_gone(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    new_draft(cx, "ada@example.com");
    let again = edit(&shell, cx, "Later");
    again.update(cx, |composer, cx| composer.ask_discard(cx));
    cx.run_until_parked();
    cx.dispatch_action(Confirm { secondary: false });
    cx.run_until_parked();
    assert!(composer(&shell, cx).is_none());
    assert!(!drafts(&shell, cx).contains(&"Later".to_owned()));
}

#[gpui::test]
fn reply_goes_on_with_the_draft_that_answers_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let mail = model.update(cx, |model, cx| {
        let id = model.rows[2].opens;
        model.open(id);
        cx.notify();
        id
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    cx.simulate_input("Half an answer");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.simulate_keystrokes("r");
    cx.run_until_parked();
    let again = composer(&shell, cx).expect("the draft is being written");
    again.read_with(cx, |composer, cx| {
        let text = composer.text.read(cx).value();
        assert!(text.contains("Half an answer"), "{text}");
        assert!(composer.start.mail.replaces.is_some());
        assert!(!text.contains("wrote:"), "the quote stays folded: {text}");
        assert!(composer.start.original.contains("wrote:"));
    });
    // The mail that is answered stays open.
    assert_eq!(model.read_with(cx, |model, _| model.open), Some(mail));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        drafts(&shell, cx)
            .iter()
            .filter(|s| s.starts_with("Re:"))
            .count(),
        1
    );
}
