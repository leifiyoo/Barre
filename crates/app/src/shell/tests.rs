use std::cell::Cell;
use std::sync::Arc;
use std::time::Duration;

use barre_core::protocol::{MessageId, Row, Settings, View};
use gpui::{EntityInputHandler, TestAppContext, VisualTestContext, px, size};
use gpui_component::Root;

use super::*;
use crate::demo::{DemoEngine, DemoState};
use crate::theme::{self, Mode};

#[gpui::test]
fn a_screen_reader_reads_the_message_that_the_keyboard_is_at(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("j j");
    cx.run_until_parked();
    let sender = model(&shell, cx, |model| model.rows[1].from.clone());
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .unwrap();
    let tree: serde_json::Value = serde_json::from_str(&tree).unwrap();
    let place = tree["active_descendant_focus"].as_str().unwrap_or_default();
    let read = tree["nodes"][place].to_string();
    assert!(read.contains(&sender), "at {place:?}: {read}");
}

/// Opens the main window on invented mail.
pub fn open(state: DemoState, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        keys::bind(cx);
        theme::apply(Mode::Light, &Settings::default(), 1.0, None, cx);
    });
    let engine = Arc::new(DemoEngine::new(state, 1_798_000_000, None));
    let mut shell = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let new = cx.new(|cx| {
            Shell::new(
                engine,
                Args::default(),
                async_channel::unbounded().1,
                1.0,
                window,
                cx,
            )
        });
        shell = Some(new.clone());
        Root::new(new, window, cx)
    });
    cx.simulate_resize(size(px(1280.0), px(800.0)));
    cx.run_until_parked();
    (shell.unwrap(), cx)
}

thread_local! {
    static IDLE: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// Tests run on threads of their own.
pub fn idle() -> Duration {
    IDLE.get()
}

pub fn set_idle(idle: Duration) {
    IDLE.set(idle);
}

impl Shell {
    pub fn model(&self) -> &Entity<Model> {
        &self.model
    }

    pub fn reader(&self) -> &Entity<ReaderPane> {
        &self.reader
    }

    pub fn push_sending(&mut self, ticket: Ticket, start: Box<Start>) {
        self.sending.push((ticket, start));
    }

    pub fn undo_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.on_undo(&keys::Undo, window, cx);
    }

    /// What the shell does when the composer says that it is closed.
    pub fn close_writing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.writing = None;
        window.focus(&self.focus, cx);
    }

    pub fn shows_folders(&self) -> bool {
        self.folders_open
    }

    pub fn is_locked(&self) -> bool {
        self.lock.is_some()
    }

    pub fn setup(&self) -> Option<&Entity<crate::setup::Setup>> {
        match &self.page {
            Page::Setup(setup, _) => Some(setup),
            _ => None,
        }
    }

    pub fn settings(&self) -> Option<&Entity<crate::settings::SettingsPane>> {
        match &self.page {
            Page::Settings(pane, _) => Some(pane),
            _ => None,
        }
    }

    pub fn holds_mail(&self) -> bool {
        self.writing.is_some()
            || !self.sending.is_empty()
            || self.undo_start.is_some()
            || self.answer_later.is_some()
            || self.finding_draft.is_some()
    }

    pub fn composer(&self) -> Option<&Entity<crate::composer::Composer>> {
        Some(&self.writing.as_ref()?.composer)
    }
}

pub fn model<R>(
    shell: &Entity<Shell>,
    cx: &VisualTestContext,
    read: impl FnOnce(&Model) -> R,
) -> R {
    shell.read_with(cx, |shell, cx| read(shell.model.read(cx)))
}

#[gpui::test]
fn letters_move_and_archive(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let ids = model(&shell, cx, |model| {
        model.rows.iter().map(|row| row.id).collect::<Vec<_>>()
    });
    cx.simulate_keystrokes("j j");
    assert_eq!(model(&shell, cx, |model| model.open), Some(ids[1]));
    cx.simulate_keystrokes("k e");
    model(&shell, cx, |model| {
        assert!(model.row(ids[0]).is_none());
        assert_eq!(model.open, Some(ids[1]));
        assert!(model.undoable.is_some());
    });
    cx.simulate_keystrokes("z");
    model(&shell, cx, |model| {
        assert_eq!(model.rows[0].id, ids[0]);
        assert!(model.undoable.is_none());
    });
}

#[gpui::test]
fn shortcuts_do_not_fire_inside_text_fields(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let rows = model(&shell, cx, |model| model.rows.len());
    cx.simulate_keystrokes("j /");
    cx.simulate_input("ejs");
    let list = shell.read_with(cx, |shell, _| shell.list.clone());
    let typed = list.read_with(cx, |list, cx| list.search_text(cx));
    assert_eq!(typed.as_deref(), Some("ejs"));
    // `Esc` returns to the list, which is unchanged.
    cx.simulate_keystrokes("escape");
    model(&shell, cx, |model| {
        assert_eq!(model.rows.len(), rows);
        assert_eq!(model.title(), "All inboxes");
        assert!(model.undoable.is_none());
    });
}

/// An input method first shows a marked draft, then replaces it.
#[gpui::test]
fn search_takes_umlauts_and_input_methods(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("/");
    cx.simulate_input("Grüße ");
    let list = shell.read_with(cx, |shell, _| shell.list.clone());
    let input = list.read_with(cx, |list, _| list.search_input()).unwrap();
    input.update_in(cx, |input, window, cx| {
        input.replace_and_mark_text_in_range(None, "にほ", None, window, cx);
        assert!(input.marked_text_range(window, cx).is_some());
        input.replace_text_in_range(None, "日本", window, cx);
        assert!(input.marked_text_range(window, cx).is_none());
    });
    input.read_with(cx, |input, _| assert_eq!(input.value(), "Grüße 日本"));
}

#[gpui::test]
fn the_undo_offer_ends_after_ten_seconds(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j e");
    cx.executor().advance_clock(Duration::from_secs(9));
    cx.run_until_parked();
    assert!(model(&shell, cx, |model| model.undoable.is_some()));
    cx.executor().advance_clock(Duration::from_secs(2));
    cx.run_until_parked();
    assert!(model(&shell, cx, |model| model.undoable.is_none()));
}

#[gpui::test]
fn every_state_and_size_draws(cx: &mut TestAppContext) {
    for (name, state) in DemoState::ALL {
        let mut own = cx.new_app();
        let (shell, cx) = open(state, &mut own);
        for (width, height) in [(1600.0, 900.0), (999.0, 700.0), (480.0, 480.0)] {
            cx.simulate_resize(size(px(width), px(height)));
            cx.simulate_keystrokes("j j");
            cx.run_until_parked();
        }
        let shown = model(&shell, cx, |model| !model.locked);
        assert!(shown, "{name}");
    }
}

fn open_message(shell: &Entity<Shell>, cx: &mut VisualTestContext, id: MessageId) {
    shell.update(cx, |shell, cx| {
        shell.model.update(cx, |model, cx| {
            model.open(id);
            cx.notify();
        });
    });
    cx.run_until_parked();
}

fn show(shell: &Entity<Shell>, cx: &mut VisualTestContext, view: View) -> Vec<Row> {
    shell.update(cx, |shell, cx| {
        shell.model.update(cx, |model, cx| {
            model.show(view);
            cx.notify();
        });
    });
    cx.run_until_parked();
    model(shell, cx, |model| model.rows.to_vec())
}

#[gpui::test]
fn keys_act_on_the_message_on_screen(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let ids = show(&shell, cx, View::AllInboxes);
    cx.simulate_keystrokes("j");
    // The command search opens messages without a click in the list.
    open_message(&shell, cx, ids[3].id);
    cx.simulate_keystrokes("e");
    cx.run_until_parked();
    model(&shell, cx, |model| {
        assert!(model.row(ids[0].id).is_some());
        assert!(model.row(ids[3].id).is_none());
    });
}

#[gpui::test]
fn a_message_outside_the_list_can_be_read_flagged_and_moved(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let inbox = show(&shell, cx, View::AllInboxes);
    let wanted = |row: &&Row| row.unread && !row.flagged;
    let id = inbox.iter().find(wanted).unwrap().id;
    let state = |rows: Vec<Row>| rows.into_iter().find(|row| row.id == id);
    show(&shell, cx, View::AllSent);
    open_message(&shell, cx, id);
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.simulate_keystrokes("s");
    let row = state(show(&shell, cx, View::AllInboxes)).unwrap();
    assert!(!row.unread && row.flagged);

    show(&shell, cx, View::AllSent);
    open_message(&shell, cx, id);
    cx.simulate_keystrokes("e");
    assert!(model(&shell, cx, |model| model.open.is_none()));
    assert!(state(show(&shell, cx, View::AllInboxes)).is_none());
}

/// Otherwise the pane would show one message and the keys would move another.
#[gpui::test]
fn marking_other_rows_closes_the_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("j");
    let list = shell.read_with(cx, |shell, _| shell.list.clone());
    list.update(cx, |list, cx| {
        let rows = list.model.read(cx).rows.clone();
        list.mark(rows[0].id, false, cx);
        list.mark(rows[1].id, false, cx);
    });
    assert!(model(&shell, cx, |model| model.open.is_none()));
}

#[gpui::test]
fn a_click_on_a_notification_opens_the_message(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let id = model(&shell, cx, |model| model.rows[2].id);
    let click = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            shell.update(cx, |shell, cx| {
                shell.open_announced(Some(id), window, cx);
            });
        });
        cx.run_until_parked();
        model(&shell, cx, |model| model.open)
    };
    cx.dispatch_action(keys::OpenSettings);
    assert!(click(cx).is_some());
    assert!(shell.read_with(cx, |shell, _| shell.settings().is_none()));
    cx.update(|window, cx| shell.update(cx, |shell, cx| shell.cover(window, cx)));
    let before = model(&shell, cx, |model| model.open);
    cx.update(|_, cx| {
        shell.update(cx, |shell, cx| {
            shell.model.update(cx, |model, _| model.close())
        })
    });
    assert_eq!((before.is_some(), click(cx)), (true, None));
}

#[gpui::test]
fn a_mail_that_no_composer_sent_says_why_it_failed(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let refused = barre_core::protocol::Event::Notice(barre_core::protocol::Notice::NotSent {
        ticket: Ticket(u64::MAX),
        reason: "The address is not valid.".into(),
    });
    shell.update_in(cx, |shell, window, cx| {
        shell.take(refused, None, window, cx)
    });
    let error = model(&shell, cx, |model| model.error.clone());
    assert_eq!(error.as_deref(), Some("The address is not valid."));
}

#[gpui::test]
fn the_list_has_the_window_until_a_mail_opens(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let width = |cx: &mut VisualTestContext| cx.debug_bounds("row-1").unwrap().size.width;
    let wide = width(cx);
    assert!(wide > px(900.0), "{wide:?}");
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert!(width(cx) < px(360.0));
    shell.update(cx, |shell, cx| {
        shell.model.update(cx, |model, cx| {
            model.close();
            cx.notify();
        });
    });
    cx.run_until_parked();
    assert_eq!(width(cx), wide);
}

#[gpui::test]
fn the_sidebar_shows_every_kind_of_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    for (name, view) in [
        ("rail-Drafts", View::AllDrafts),
        ("rail-Sent", View::AllSent),
        ("rail-Archive", View::AllArchived),
        ("rail-Trash", View::AllTrash),
        ("rail-Inbox", View::AllInboxes),
    ] {
        crate::reader::tests::click(name, cx);
        assert_eq!(model(&shell, cx, |model| model.view.clone()), view);
    }
}

#[gpui::test]
fn the_button_and_the_key_look_for_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let asked = |cx: &mut VisualTestContext| {
        shell.update(cx, |shell, cx| {
            shell.list.update(cx, |list, _| list.asked.take().is_some())
        })
    };
    let button = cx.debug_bounds("refresh").unwrap().center();
    cx.simulate_click(button, gpui::Modifiers::default());
    assert!(asked(cx));
    cx.simulate_keystrokes("f5");
    assert!(asked(cx));
}
