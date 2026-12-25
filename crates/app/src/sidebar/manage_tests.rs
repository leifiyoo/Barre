use barre_core::protocol::{Command, Event, Notice, Role, View};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext};
use gpui_component::dialog::Confirm;

use crate::demo::DemoState;
use crate::reader::tests::click;
use crate::shell::Shell;
use crate::shell::tests::open;

fn names(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<String> {
    shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        let first = &model.accounts[0].id;
        let all = model.folders[first].iter();
        all.map(|folder| folder.name.clone()).collect()
    })
}

#[gpui::test]
fn a_new_folder_gets_the_typed_name(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.dispatch_action(crate::keys::ShowFolders);
    cx.run_until_parked();
    click("account-1", cx);
    click("new-folder-1", cx);
    cx.simulate_input("  Taxes ");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(names(&shell, cx).last().map(String::as_str), Some("Taxes"));
}

#[gpui::test]
fn the_button_below_the_name_creates_the_folder(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.dispatch_action(crate::keys::ShowFolders);
    cx.run_until_parked();
    click("account-1", cx);
    click("new-folder-1", cx);
    cx.simulate_input("Taxes");
    click("folder-name-ok", cx);
    assert_eq!(names(&shell, cx).last().map(String::as_str), Some("Taxes"));
}

#[gpui::test]
fn a_folder_shows_while_the_server_makes_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let account = shell.read_with(cx, |shell, cx| shell.model().read(cx).accounts[0].id);
    let waits = |cx: &mut VisualTestContext| {
        shell.read_with(cx, |shell, cx| {
            shell.model().read(cx).waiting_folders(account).count()
        })
    };
    let ask = |cx: &mut VisualTestContext| {
        shell.update(cx, |shell, cx| {
            shell.model().update(cx, |model, cx| {
                model.make_folder(account, "Taxes".into());
                cx.notify();
            });
        });
    };
    ask(cx);
    assert_eq!(waits(cx), 1);
    // The answer of the server takes its place.
    cx.run_until_parked();
    assert_eq!(waits(cx), 0);
    assert!(names(&shell, cx).contains(&"Taxes".into()));
    // A refusal does not leave it waiting.
    ask(cx);
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, _| {
            model.apply(Event::Notice(Notice::Error("No.".into())));
        });
    });
    assert_eq!(waits(cx), 0);
}

#[gpui::test]
fn the_trash_is_emptied_only_after_a_yes(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let trash = shell.read_with(cx, |shell, cx| {
        let model = shell.model().read(cx);
        let mut all = model.folders[&model.accounts[0].id].iter();
        let trash = all.find(|folder| folder.role == Some(Role::Trash));
        trash.map(|folder| folder.id)
    });
    let trash = trash.expect("a trash folder");
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, cx| {
            // Something to empty.
            let inbox = model.rows.iter().map(|row| row.id).collect();
            model.send(Command::Delete(inbox));
            model.show(View::Folder(trash));
            cx.notify();
        });
    });
    cx.run_until_parked();
    let rows = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        shell.read_with(cx, |shell, cx| shell.model().read(cx).rows.len())
    };
    let before = rows(cx);
    assert!(before > 0);
    click("empty-trash", cx);
    cx.simulate_keystrokes("escape");
    assert_eq!(rows(cx), before);
    click("empty-trash", cx);
    cx.run_until_parked();
    cx.dispatch_action(Confirm { secondary: false });
    assert_eq!(rows(cx), 0);
}

#[gpui::test]
fn a_right_click_deletes_a_folder_after_a_yes(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.dispatch_action(crate::keys::ShowFolders);
    cx.run_until_parked();
    click("account-1", cx);
    assert!(names(&shell, cx).contains(&"Travel".into()));
    let row = cx.debug_bounds("folder-16").expect("the folder");
    cx.simulate_mouse_down(row.center(), MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("down down enter");
    cx.run_until_parked();
    assert!(names(&shell, cx).contains(&"Travel".into()));
    cx.dispatch_action(Confirm { secondary: false });
    cx.run_until_parked();
    assert!(!names(&shell, cx).contains(&"Travel".into()));
}
