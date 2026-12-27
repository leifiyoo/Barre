use std::path::PathBuf;
use std::time::Duration;

use barre_core::protocol::{Command, FolderId, TextSize, View};
use gpui::{TestAppContext, VisualTestContext, px, size};

use super::*;
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

/// The iCloud drafts and sent folders of the demo.
const DRAFTS: FolderId = FolderId(12);

pub fn composer(shell: &Entity<Shell>, cx: &VisualTestContext) -> Option<Entity<Composer>> {
    shell.read_with(cx, |shell, _| shell.composer().cloned())
}

/// The subjects a view shows.
fn subjects(shell: &Entity<Shell>, cx: &mut VisualTestContext, view: View) -> Vec<String> {
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    model.update(cx, |model, cx| {
        model.show(view);
        cx.notify();
    });
    cx.run_until_parked();
    model.read_with(cx, |model, _| {
        model.rows.iter().map(|row| row.subject.clone()).collect()
    })
}

pub fn drafts(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<String> {
    let folder = shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        let mut all = model.folders.values().flatten();
        let found = all.find(|folder| {
            folder.role == Some(barre_core::protocol::Role::Drafts) && folder.id.0 < 20
        });
        found.map_or(DRAFTS, |folder| folder.id)
    });
    subjects(shell, cx, View::Folder(folder))
}

#[gpui::test]
fn a_mail_is_written_by_keyboard_and_undone(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c");
    cx.simulate_input("mia@example.com");
    cx.simulate_keystrokes("tab tab");
    cx.simulate_input("cej"); // Letters are text here, not shortcuts.
    cx.simulate_keystrokes("tab");
    cx.simulate_input("Grüße");
    cx.simulate_keystrokes("ctrl-enter");
    cx.run_until_parked();
    let composing = composer(&shell, cx).unwrap();
    composing.read_with(cx, |composer, _| assert_eq!(composer.phase, Phase::Sent));
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert!(composer(&shell, cx).is_none());
    assert!(subjects(&shell, cx, View::AllSent).contains(&"cej".to_owned()));

    cx.simulate_keystrokes("z");
    cx.run_until_parked();
    let again = composer(&shell, cx).unwrap();
    again.read_with(cx, |composer, cx| {
        assert_eq!(composer.to.read(cx).value(), "mia@example.com");
        assert_eq!(composer.text.read(cx).value(), "Grüße\n\nRobin");
    });
    assert!(!subjects(&shell, cx, View::AllSent).contains(&"cej".to_owned()));
}

#[gpui::test]
fn a_wrong_recipient_is_named_and_nothing_is_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c ctrl-enter");
    let composing = composer(&shell, cx).unwrap();
    let error = |cx: &VisualTestContext| {
        composing.read_with(cx, |composer, _| composer.error.clone().unwrap_or_default())
    };
    assert_eq!(error(cx), "Add a recipient.");
    cx.simulate_input("mia");
    cx.simulate_keystrokes("ctrl-enter");
    assert_eq!(error(cx), "\"mia\" is not a mail address.");
    composing.read_with(cx, |composer, _| assert_eq!(composer.phase, Phase::Writing));
}

#[gpui::test]
fn closing_keeps_a_draft_only_if_something_was_written(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = drafts(&shell, cx).len();
    cx.simulate_keystrokes("c escape");
    cx.run_until_parked();
    assert!(composer(&shell, cx).is_none());
    assert_eq!(drafts(&shell, cx).len(), before);

    cx.simulate_keystrokes("c tab tab");
    cx.simulate_input("Later");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    let after = drafts(&shell, cx);
    assert!(after.len() == before + 1 && after.contains(&"Later".to_owned()));

    // Reply goes on with a draft, and saving it again makes no second one.
    let place = after.iter().position(|subject| subject == "Later").unwrap();
    cx.simulate_keystrokes(&vec!["j"; place + 1].join(" "));
    cx.simulate_keystrokes("r");
    cx.simulate_input("More");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(drafts(&shell, cx).len(), before + 1);
}

#[gpui::test]
fn opening_another_message_saves_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    // The answer waits for the message, which is still on its way.
    // The first row is the pinned one.
    cx.simulate_keystrokes("j j r");
    cx.run_until_parked();
    cx.simulate_input("Yes");
    let list = shell.read_with(cx, |shell, _| shell.model().clone());
    list.update(cx, |model, cx| {
        let id = model.rows[3].id;
        model.open(id);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(composer(&shell, cx).is_none());
    assert!(drafts(&shell, cx).contains(&"Re: Studio visit on Thursday".to_owned()));
}

#[gpui::test]
fn forwarding_takes_the_files_and_each_can_be_removed(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j j f");
    cx.run_until_parked();
    let composing = composer(&shell, cx).unwrap();
    composing.update(cx, |composer, cx| {
        assert_eq!(composer.start.mail.parts.len(), 2);
        composer.remove_file(0);
        composer.remove_file(9);
        assert_eq!(composer.start.mail.parts.len(), 1);
        assert_eq!(composer.start.kept[0].name, "greens.png");
        composer.attach(vec![PathBuf::from("gone.txt")], cx);
    });
    cx.run_until_parked();
    composing.read_with(cx, |composer, _| {
        assert_eq!(
            composer.error.as_deref(),
            Some("\"gone.txt\" could not be read.")
        );
    });
}

#[gpui::test]
fn everything_stays_reachable_in_the_smallest_window(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    model.read_with(cx, |model, _| {
        let mut settings = model.settings.clone();
        settings.text_size = TextSize::Largest;
        model.send(Command::SetSettings(Box::new(settings)));
    });
    cx.simulate_resize(size(px(480.0), px(480.0)));
    cx.simulate_keystrokes("c");
    let composer = composer(&shell, cx).unwrap();
    composer.update(cx, |composer, cx| {
        composer.copies = true;
        composer.error = Some("\"mia\" is not a mail address.".into());
        composer.files = vec![
            DraftFile {
                name: "a.txt".into(),
                mime: "text/plain".into(),
                bytes: vec![0; 3],
            };
            6
        ];
        cx.notify();
    });
    cx.run_until_parked();
    let actions = cx.debug_bounds("composer-actions").unwrap();
    assert!(actions.bottom() <= px(480.0), "{actions:?}");
    let text = cx.debug_bounds("composer-text").unwrap();
    assert!(text.size.height >= px(48.0), "{text:?}");
}

/// A field that outlives its composer keeps what was typed, and Barre gets slower
/// with every mail that is written.
#[gpui::test]
fn closing_lets_the_fields_go(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("c");
    cx.run_until_parked();
    let (to, subject, text) = composer(&shell, cx).unwrap().read_with(cx, |composer, _| {
        (
            composer.to.downgrade(),
            composer.subject.downgrade(),
            composer.text.downgrade(),
        )
    });
    // The library keeps the field that had the keyboard last, so another mail
    // takes that place.
    cx.simulate_keystrokes("escape c escape");
    cx.run_until_parked();
    to.assert_released();
    subject.assert_released();
    text.assert_released();
}
