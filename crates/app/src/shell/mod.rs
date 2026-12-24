//! The main window: a rail of icons, the list, and the mail on its sheet.

mod actions;
#[cfg(test)]
mod ask_tests;
mod asks;
mod broken;
mod compose;
mod events;
#[cfg(test)]
mod mark_tests;
mod notices;
mod overlay;
mod pages;
#[cfg(test)]
pub mod tests;
mod undo;
mod update;

use std::sync::Arc;
use std::time::Duration;

use async_channel::Receiver;
use barre_core::protocol::{Engine, MessageId, ThemeChoice, Ticket, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Subscription, Task, Window,
    div, px,
};

use gpui_component::v_flex;

use crate::args::{Args, Screen};
use crate::ask::Ask;
use crate::composer::{Kind, Start};
use crate::keys;
use crate::layout::{GAP, Panes, list_width, panes};
use crate::list::ListPane;
use crate::lock::{AutoLock, LockScreen};
use crate::model::Model;
use crate::motion;
use crate::reader::ReaderPane;
use crate::sidebar;
use crate::theme::ActiveLook;
use compose::Writing;
pub use notices::APP_ID;
use notices::Notices;
use pages::Page;
use update::Updates;

pub struct Shell {
    model: Entity<Model>,
    list: Entity<ListPane>,
    reader: Entity<ReaderPane>,
    /// Has the focus when no field has it, so that shortcuts work.
    focus: FocusHandle,
    page: Page,
    /// Covers everything while the app is locked.
    lock: Option<Entity<LockScreen>>,
    writing: Option<Writing>,
    /// An answer to a message whose content is still on its way.
    answer_later: Option<(MessageId, Kind)>,
    /// The mail that undo brings back.
    undo_start: Option<(Ticket, Box<Start>)>,
    /// Mails that the engine has not answered yet.
    sending: Vec<(Ticket, Box<Start>)>,
    /// The panel with all folders lies over the list.
    folders_open: bool,
    /// Ends the message about an error.
    error_timer: Option<Task<()>>,
    /// The view the list showed, to notice a choice of a folder.
    view: View,
    /// What to show once the first mail is here. From the command line.
    start: Option<Screen>,
    /// From the command line. Wins over the setting.
    theme: Option<ThemeChoice>,
    system_scale: f32,
    /// Listens to the command search while it is open.
    search: Option<Subscription>,
    /// Hides the undo pill after a while.
    undo_timer: Option<Task<()>>,
    notices: Notices,
    updates: Updates,
    /// What Windows wants opened, until mail is on screen.
    asked: Option<Ask>,
    _asks: Task<()>,
    _clicks: Task<()>,
    _auto_lock: AutoLock,
    _events: Task<()>,
    _subscriptions: [Subscription; 2],
}

/// How long nobody touched the computer.
#[cfg(not(test))]
const IDLE: fn() -> Duration = barre_platform::idle::idle_time;
/// Tests must not depend on whether somebody sits at the computer.
#[cfg(test)]
const IDLE: fn() -> Duration = tests::idle;

impl Shell {
    pub fn new(
        engine: Arc<dyn Engine>,
        args: Args,
        asks: Receiver<Ask>,
        system_scale: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let model = cx.new(|_| Model::new(engine.clone(), !args.demo));
        let updates = Updates::new(&args, cx);
        model.update(cx, |model, _| model.updates = updates.possible());
        let (notices, clicks) = Notices::start(!args.demo && !cfg!(test));
        let shell = Self {
            list: cx.new(|cx| ListPane::new(model.clone(), focus.clone(), cx)),
            reader: cx.new(|cx| ReaderPane::new(model.clone(), cx)),
            focus,
            page: Page::Mail,
            lock: None,
            writing: None,
            answer_later: None,
            undo_start: None,
            sending: Vec::new(),
            folders_open: false,
            error_timer: None,
            view: View::AllInboxes,
            start: Some(args.screen),
            theme: args.theme,
            system_scale,
            search: None,
            undo_timer: None,
            notices,
            updates,
            asked: None,
            _asks: Self::wait_for_asks(asks, window, cx),
            _clicks: Self::wait_for_clicks(clicks, window, cx),
            _auto_lock: AutoLock::start(IDLE, window, cx),
            _events: Self::listen(&engine, window, cx),
            _subscriptions: [
                cx.observe_window_appearance(window, |this, window, cx| this.restyle(window, cx)),
                cx.observe(&model, |this, _, cx| {
                    this.leave_composer(cx);
                    if this.model.read(cx).error.is_some() && this.error_timer.is_none() {
                        this.start_error_timer(cx);
                    }
                    let view = &this.model.read(cx).view;
                    if *view != this.view {
                        this.view = view.clone();
                        this.folders_open = false;
                    }
                    cx.notify();
                }),
            ],
            model,
        };
        shell.restyle(window, cx);
        let this = cx.entity().downgrade();
        window.on_window_should_close(cx, move |_, cx| {
            // Fails only when the window is gone already.
            let _ = this.update(cx, |this, cx| this.leave(cx));
            true
        });
        shell
    }

    /// The window is about to close.
    fn leave(&mut self, cx: &mut Context<Self>) {
        self.keep_writing(cx);
        self.notices.end();
    }

    fn reading(&self, cx: &Context<Self>) -> bool {
        self.model.read(cx).open.is_some() || self.writing.is_some()
    }

    /// The icons and the list lie on the window itself. The mail is the only sheet
    /// on it, so there is one edge to look at and not three.
    fn mail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let alone = panes(window, cx) == Panes::One;
        let reading = self.reading(cx);
        let list = div()
            .h_full()
            .map(|pane| match alone {
                true => pane.flex_1().min_w_0(),
                false => pane.w(list_width(cx)).flex_none(),
            })
            .child(self.list.clone());
        let below = self.writes_below(window, cx);
        self.reader.update(cx, |reader, _| reader.answering = below);
        let composer = self.writing.as_ref().map(|open| open.composer.clone());
        if let Some(composer) = composer {
            composer.update(cx, |composer, cx| composer.set_small(below, cx));
        }
        let shown = match &self.writing {
            Some(writing) if below => v_flex()
                .size_full()
                .child(div().flex_1().min_h_0().child(self.reader.clone()))
                .child(motion::open(
                    div().flex_none().child(writing.composer.clone()),
                    ("answer", writing.composer.entity_id()),
                ))
                .into_any_element(),
            Some(writing) => motion::open(
                div().size_full().child(writing.composer.clone()),
                ("composer", writing.composer.entity_id()),
            )
            .into_any_element(),
            None => self.reader.clone().into_any_element(),
        };
        let undo = self.undo_pill(cx);
        div()
            .size_full()
            .relative()
            .flex()
            .when(!alone || !reading, |row| {
                row.child(sidebar::rail(&self.model, cx)).child(list)
            })
            .when(!alone || reading, |row| {
                row.child(
                    div()
                        .h_full()
                        .flex_1()
                        .min_w_0()
                        .p(px(GAP))
                        .when(!alone, |place| place.pl_0())
                        .child(sheet(cx).child(shown)),
                )
            })
            .children(self.folder_panel(cx))
            .children(undo)
            .into_any_element()
    }
}

/// The surface that something is read or written on.
pub fn sheet(cx: &App) -> gpui::Div {
    div()
        .size_full()
        .rounded(px(12.0))
        .overflow_hidden()
        .bg(cx.look().canvas)
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let content = self.content(window, cx);
        div()
            // Letters are shortcuts only where mail is on screen.
            .key_context(match self.shows_mail() {
                true => "Barre Mail",
                false => "Barre",
            })
            // Without a name and a role, screen readers would not learn where the
            // focus is.
            .id("shell")
            .role(Role::Group)
            .aria_label("Barre")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(look.frame)
            .text_color(look.ink)
            .on_action(cx.listener(Self::on_archive))
            .on_action(cx.listener(Self::on_delete))
            .on_action(cx.listener(Self::on_spam))
            .on_action(cx.listener(Self::on_flag))
            .on_action(cx.listener(Self::on_read))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_close))
            .on_action(cx.listener(Self::on_write))
            .on_action(cx.listener(Self::on_write_to))
            .on_action(cx.listener(Self::on_settings))
            .on_action(cx.listener(Self::on_lock))
            .on_action(cx.listener(Self::on_search_all))
            .on_action(cx.listener(|this, _: &keys::Reply, window, cx| {
                this.answer(Kind::Reply, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::ReplyAll, window, cx| {
                this.answer(Kind::ReplyAll, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Forward, window, cx| {
                this.answer(Kind::Forward, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Next, _, cx| this.step(true, cx)))
            .on_action(cx.listener(|this, _: &keys::Previous, _, cx| this.step(false, cx)))
            .on_action(cx.listener(|this, _: &keys::MarkNext, window, cx| {
                this.mark(window, cx, |list, cx| list.extend(true, cx));
            }))
            .on_action(cx.listener(|this, _: &keys::MarkPrevious, window, cx| {
                this.mark(window, cx, |list, cx| list.extend(false, cx));
            }))
            .on_action(cx.listener(|this, _: &keys::MarkAll, window, cx| {
                this.mark(window, cx, |list, cx| list.mark_all(cx));
            }))
            .on_action(cx.listener(|this, _: &keys::SearchMail, window, cx| {
                this.list
                    .update(cx, |list, cx| list.start_search(window, cx));
            }))
            .on_action(cx.listener(Self::on_show_folders))
            .on_action(cx.listener(Self::on_show_update))
            .on_action(cx.listener(Self::on_install_update))
            .on_action(cx.listener(Self::on_sign_in_again))
            .child(content)
            .children(self.error_pill(cx))
    }
}
