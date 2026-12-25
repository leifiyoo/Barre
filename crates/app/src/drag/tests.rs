use barre_core::protocol::{Role, View};
use gpui::{Entity, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};

use crate::demo::DemoState;
use crate::model::Model;
use crate::shell::Shell;
use crate::shell::tests::open;

fn read<T>(shell: &Entity<Shell>, cx: &mut VisualTestContext, what: impl FnOnce(&Model) -> T) -> T {
    shell.read_with(cx, |shell, cx| what(shell.model().read(cx)))
}

fn ids(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<i64> {
    read(shell, cx, |model| {
        model.rows.iter().map(|row| row.id.0).collect()
    })
}

fn show(shell: &Entity<Shell>, view: View, cx: &mut VisualTestContext) {
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, cx| {
            model.show(view);
            cx.notify();
        });
    });
    cx.run_until_parked();
}

/// Takes the row and moves a little, which starts a drag.
fn take(row: &'static str, cx: &mut VisualTestContext) {
    let from = cx.debug_bounds(row).unwrap().center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    let away = from + point(px(40.0), px(0.0));
    cx.simulate_mouse_move(away, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
}

/// Holds what was taken over `goal` and lets go.
fn drop_on(goal: &str, cx: &mut VisualTestContext) {
    let goal: &'static str = goal.to_owned().leak();
    let to = cx.debug_bounds(goal).unwrap().center();
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

/// Opens an account under the carried mail, and gives the name of its folder with
/// this role, or of the one without any.
fn folder(shell: &Entity<Shell>, role: Option<Role>, cx: &mut VisualTestContext) -> String {
    let (account, id) = read(shell, cx, |model| {
        let first = model.accounts[0].id;
        let folders = &model.folders[&first];
        let found = folders.iter().find(|one| one.role == role).unwrap();
        (first.0, found.id.0)
    });
    let line: &'static str = format!("account-{account}").leak();
    let line = cx.debug_bounds(line).unwrap().center();
    cx.simulate_mouse_move(line, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    format!("folder-{id}")
}

#[gpui::test]
fn a_mail_is_dragged_onto_a_folder_and_can_be_taken_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = ids(&shell, cx);
    take("row-1", cx);
    assert!(read(&shell, cx, |model| model.undoable.is_none()));
    let goal = folder(&shell, None, cx);
    drop_on(&goal, cx);
    let after = ids(&shell, cx);
    assert!(!after.contains(&before[1]) && after.contains(&before[0]));
    let undoable = read(&shell, cx, |model| model.undoable.clone());
    assert_eq!(undoable.as_deref(), Some("Moved"));
    // The folders were only open for the drop.
    assert!(shell.read_with(cx, |shell, _| !shell.shows_folders()));
    assert!(read(&shell, cx, |model| model.open.is_none()));
    cx.dispatch_action(crate::keys::Undo);
    cx.run_until_parked();
    assert_eq!(ids(&shell, cx), before);
}

#[gpui::test]
fn marked_mails_are_carried_together(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = ids(&shell, cx);
    shell.update(cx, |shell, cx| {
        shell.model().update(cx, |model, cx| {
            let (second, third) = (model.rows[1].id, model.rows[2].id);
            model.mark(second, false);
            model.mark(third, false);
            cx.notify();
        });
    });
    cx.run_until_parked();
    take("row-1", cx);
    drop_on("rail-Archive", cx);
    let after = ids(&shell, cx);
    assert!(!after.contains(&before[1]) && !after.contains(&before[2]));
    assert!(after.contains(&before[0]) && after.contains(&before[3]));
}

#[gpui::test]
fn dragging_into_the_trash_never_deletes_for_good(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = ids(&shell, cx);
    take("row-0", cx);
    drop_on("rail-Trash", cx);
    assert!(!ids(&shell, cx).contains(&before[0]));
    show(&shell, View::AllTrash, cx);
    let trashed = ids(&shell, cx);
    assert!(trashed.contains(&before[0]));
    take("row-0", cx);
    drop_on("rail-Trash", cx);
    assert_eq!(ids(&shell, cx), trashed);
}

#[gpui::test]
fn escape_puts_the_mail_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = ids(&shell, cx);
    take("row-1", cx);
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    drop_on("rail-Archive", cx);
    assert_eq!(ids(&shell, cx), before);
}

#[gpui::test]
fn folders_that_cannot_take_mail_do_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = ids(&shell, cx);
    // Every mail here is in an inbox already, and nothing turns into a sent one.
    for role in [Role::Inbox, Role::Sent, Role::Drafts] {
        take("row-1", cx);
        let goal = folder(&shell, Some(role), cx);
        drop_on(&goal, cx);
        assert_eq!(ids(&shell, cx), before, "{role:?}");
    }
    // A draft is not mail that can be carried.
    show(&shell, View::AllDrafts, cx);
    take("row-0", cx);
    assert!(cx.update(|_, cx| !cx.has_active_drag()));
}
