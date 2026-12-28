//! The main window: the sidebar, the list, and the mail on its sheet.

mod actions;
mod answer;
#[cfg(test)]
mod ask_tests;
mod asks;
mod back;
mod background;
mod broken;
mod compose;
mod divider;
mod events;
mod follow;
#[cfg(test)]
mod mark_tests;
mod notices;
mod overlay;
pub mod pages;
mod placed;
mod quit;
#[cfg(test)]
pub mod tests;
mod undo;
mod update;
mod welcome;
#[cfg(test)]
mod welcome_tests;

use barre_i18n::Language;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use async_channel::Receiver;
use barre_core::protocol::{Command, Engine, MessageId, ThemeChoice, Ticket, View};
use barre_platform::window::Curtain;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Subscription, Task, Window,
    div, px,
};
use gpui_component::WindowExt as _;

use gpui_component::v_flex;

use crate::args::{Args, Screen};
use crate::ask::Ask;
use crate::composer::{Kind, Start};
use crate::keys;
use crate::layout::{GAP, Panes, lights, panes, sheet_round, sidebar_width};
use crate::list::ListPane;
use crate::lock::{AutoLock, LockScreen};
use crate::model::Model;
use crate::motion;
use crate::reader::ReaderPane;
use crate::settings::Section;
use crate::sidebar;
use crate::theme::ActiveLook;
use crate::ui::Faces;
use crate::ui::pointer_menu;
pub(crate) use actions::{MANY, ask_delete};
use background::Background;
use compose::Writing;
pub use notices::APP_ID;
use notices::Notices;
use pages::{Page, sheet};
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
    /// Opens the window of the opening animation, or waits for its turn.
    opening: Option<Task<()>>,
    /// The window is invisible, because the opening may come first.
    curtain: Option<Curtain>,
    /// False for invented mail and in tests, which show no opening by themselves.
    welcomes: bool,
    /// It was there before this window, and has to be remembered.
    opened: bool,
    /// Where the divider is while it is dragged.
    list_drag: Option<u16>,
    /// An answer to a message whose content is still on its way.
    answer_later: Option<(MessageId, Kind)>,
    /// An answer that waits to hear whether a draft of it exists.
    finding_draft: Option<(MessageId, Kind)>,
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
    /// The language that the parts on screen were made in.
    spoken: Language,
    /// Listens to the command search while it is open.
    search: Option<Subscription>,
    /// Hides the undo pill after a while.
    undo_timer: Option<Task<()>>,
    notices: Notices,
    background: Background,
    /// `None` for invented mail and in tests.
    placed: Option<placed::Placed>,
    updates: Updates,
    /// The mail that was closed last, for the button that goes forward.
    left: Option<barre_core::protocol::MessageId>,
    /// What Windows wants opened, until mail is on screen.
    asked: Option<Ask>,
    _asks: Task<()>,
    _clicks: Task<()>,
    _tray: Task<()>,
    _auto_lock: AutoLock,
    _events: Task<()>,
    _subscriptions: [Subscription; 4],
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
        let asked = engine.clone();
        Faces::begin(Rc::new(move |site| asked.send(Command::Face(site))), cx);
        let updates = Updates::new(&args, cx);
        let (notices, clicks) = Notices::start(!args.demo && !cfg!(test));
        let real = !args.demo && !cfg!(test);
        let (background, choices) = Background::start(real, args.background);
        let shell = Self {
            list: cx.new(|cx| ListPane::new(model.clone(), focus.clone(), cx)),
            reader: cx.new(|cx| ReaderPane::new(model.clone(), cx)),
            focus,
            page: Page::Mail,
            lock: None,
            writing: None,
            opening: None,
            curtain: None,
            welcomes: real && !args.background,
            opened: args.opened,
            list_drag: None,
            answer_later: None,
            finding_draft: None,
            undo_start: None,
            left: None,
            sending: Vec::new(),
            folders_open: false,
            error_timer: None,
            view: View::AllInboxes,
            start: Some(args.screen),
            theme: args.theme,
            system_scale,
            spoken: barre_i18n::current(),
            search: None,
            undo_timer: None,
            notices,
            background,
            placed: None,
            updates,
            asked: None,
            _asks: Self::wait_for_asks(asks, window, cx),
            _clicks: Self::wait_for_clicks(clicks, window, cx),
            _tray: Self::wait_for_tray(choices, window, cx),
            _auto_lock: AutoLock::start(IDLE, window, cx),
            _events: Self::listen(&engine, window, cx),
            _subscriptions: [
                cx.observe_window_appearance(window, |this, window, cx| this.restyle(window, cx)),
                cx.on_focus_lost(window, Self::regain_focus),
                cx.observe_in(&model, window, |this, _, window, cx| {
                    this.follow_unread(false, window, cx);
                    this.leave_composer(cx);
                    let model = this.model.read(cx);
                    let says = model.error.is_some() || model.news.is_some();
                    if says && this.error_timer.is_none() {
                        this.start_error_timer(cx);
                    }
                    let view = &this.model.read(cx).view;
                    if *view != this.view {
                        this.view = view.clone();
                        this.folders_open = false;
                    }
                    cx.notify();
                }),
                cx.observe_window_activation(window, |this, window, cx| {
                    if window.is_window_active() {
                        // No dialog for scheduled mail: Barre is back at once.
                        #[cfg(target_os = "macos")]
                        if crate::takeover::start_the_new_one() {
                            return this.quit(window, cx);
                        }
                        this.follow_unread(true, window, cx);
                        if let pages::Page::Settings(page, _) = &this.page {
                            page.update(cx, |page, cx| page.look_again(cx));
                        }
                    }
                }),
            ],
            model,
        };
        shell.restyle(window, cx);
        // Windows never showed it. Elsewhere it opens first and then leaves.
        if shell.background.away && cfg!(not(windows)) {
            window.defer(cx, background::put_away);
        }
        let this = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let closes = this.update(cx, |this, cx| this.closing(window, cx));
            // Fails only when the window is gone already.
            closes.unwrap_or(true)
        });
        shell.keep_on_quit(engine, cx);
        shell
    }

    /// Actions start where the focus is. A row that had it can leave with its
    /// panel, and then no key and no button would do anything.
    fn regain_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A dialog looks after its own.
        if !window.has_active_dialog(cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// The window is about to close.
    fn leave(&mut self, cx: &mut Context<Self>) {
        self.keep_writing(cx);
        self.save_place();
        self.update_on_the_way_out(cx);
        self.notices.end();
        self.background.end();
    }

    fn reading(&self, cx: &Context<Self>) -> bool {
        self.model.read(cx).open.is_some() || self.writing.is_some()
    }

    /// The list fills the window. A mail comes in from the right, and the list
    /// makes room for it. Both keep their final width inside, so that nothing is laid
    /// out anew while they move.
    fn mail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let alone = panes(window, cx) == Panes::One;
        let part = motion::surface("mail-comes-in", self.reading(cx), window, cx);
        let shown = self.read_or_written(window, cx);
        let side = sidebar_width(window, cx);
        let all = crate::frame::width(window);
        let (list, reader) = match alone {
            true => (all - side - px(GAP), all),
            false => {
                let beside = self.list_width(window, cx);
                let list = motion::between(all - side - px(GAP), beside, part);
                (list, all - side - beside)
            }
        };
        let look = *cx.look();
        // What the line above the list has room for, without the growth of large text.
        let beside = !alone && self.reading(cx);
        let room = if beside {
            self.list_width(window, cx)
        } else {
            all - side - px(GAP)
        };
        let room = room.as_f32() / cx.look().scale();
        // One column covers the other, so only the list beside a mail gets narrow.
        // Beside a mail the list lies on the frame of the window, alone on a sheet.
        let under = match alone {
            true => look.canvas,
            false => look.frame.blend(look.canvas.opacity(1.0 - part)),
        };
        self.list.update(cx, |list, _| {
            list.under = under;
            list.narrow = if alone { 1.0 } else { part };
            list.width = room;
        });
        let covered = alone && part >= 1.0;
        let undo = self.undo_pill(window, cx);
        let rail = (!covered).then(|| self.rail(window, cx));
        let row = div()
            .size_full()
            .relative()
            .overflow_hidden()
            .flex()
            .children(rail)
            .when(!covered, |row| {
                row.child(
                    div().h_full().flex_none().w(list).py(px(GAP)).child(
                        div()
                            .size_full()
                            .rounded(sheet_round())
                            .overflow_hidden()
                            // Without a mail the list is the sheet.
                            .bg(look.canvas.opacity(if alone { 1.0 } else { 1.0 - part }))
                            .child(self.list.clone()),
                    ),
                )
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(all - reader * part)
                    .w(reader)
                    .p(px(GAP))
                    .map(|place| match alone {
                        // It covers the sidebar, and with it the room for the
                        // buttons of macOS.
                        true => place
                            .pt(lights(window).max(px(GAP)))
                            // Below it the list leaves, so it is glass only when it
                            // is alone.
                            .when(!covered, |place| place.bg(look.frame))
                            .when(part > 0.0, |place| place.occlude()),
                        false => place.pl_0(),
                    })
                    .child(sheet(cx).child(shown)),
            )
            .children((!alone && part >= 1.0).then(|| self.divider(side + list, cx)))
            .children(self.folder_panel(window, cx))
            .children(undo);
        self.follow_divider(row, cx).into_any_element()
    }

    pub(super) fn rail(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let this = cx.weak_entity();
        let go = move |view: View, window: &mut Window, cx: &mut App| {
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.show_mail(window, cx);
                this.model.update(cx, |model, cx| {
                    model.show(view);
                    cx.notify();
                });
            });
        };
        sidebar::rail(&self.model, Rc::new(go), window, cx)
    }

    /// What lies on the sheet.
    fn read_or_written(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let below = self.writes_below(window, cx);
        self.reader.update(cx, |reader, _| reader.answering = below);
        let composer = self.writing.as_ref().map(|open| open.composer.clone());
        if let Some(composer) = composer {
            composer.update(cx, |composer, cx| composer.set_small(below, cx));
        }
        match &self.writing {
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
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.follow_screen(window, cx);
        let look = *cx.look();
        let content = self.content(window, cx);
        let pane = div()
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
            .on_action(cx.listener(Self::on_mail_from))
            .on_action(cx.listener(Self::on_filter_from))
            .on_action(cx.listener(Self::on_snooze))
            .on_action(cx.listener(Self::on_unsnooze))
            .on_action(cx.listener(Self::on_flag))
            .on_action(cx.listener(Self::on_read))
            .on_action(cx.listener(Self::on_unread_only))
            .on_action(cx.listener(Self::on_undo))
            .on_action(cx.listener(Self::on_refresh))
            .on_action(cx.listener(Self::on_close))
            .on_action(cx.listener(Self::on_write))
            .on_action(cx.listener(Self::on_write_to))
            .on_action(cx.listener(Self::on_show_welcome))
            .on_action(cx.listener(|this, _: &keys::OpenSettings, window, cx| {
                this.go_to_settings(Section::Accounts, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::OpenNewsletters, window, cx| {
                this.go_to_settings(Section::Newsletters, window, cx);
            }))
            .on_action(cx.listener(Self::on_lock))
            .on_action(cx.listener(Self::on_search_all))
            .on_action(cx.listener(|this, _: &keys::Reply, window, cx| {
                this.answer(Kind::Reply, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::ReplyAll, window, cx| {
                this.answer(Kind::ReplyAll, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::WriteAgain, window, cx| {
                this.answer(Kind::Again, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Forward, window, cx| {
                this.answer(Kind::Forward, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Print, window, cx| {
                this.reader
                    .update(cx, |reader, cx| reader.print(window, cx));
            }))
            .on_action(cx.listener(Self::on_find))
            .on_action(cx.listener(|this, _: &keys::ResetZoom, _, cx| {
                this.reader.update(cx, ReaderPane::reset_zoom);
            }))
            .on_action(cx.listener(|this, _: &keys::PageDown, window, cx| {
                this.turn_page(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::PageUp, window, cx| {
                this.turn_page(false, window, cx);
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
                // With a mail open, its text is meant, and never the whole list.
                let open = this.model.read(cx).open.is_some();
                if open && (this.writing.is_none() || this.writes_below(window, cx)) {
                    this.reader
                        .update(cx, |reader, cx| reader.select_all(window, cx));
                } else {
                    this.mark(window, cx, |list, cx| list.mark_all(cx));
                }
            }))
            .on_action(cx.listener(|this, _: &keys::SearchMail, window, cx| {
                this.list
                    .update(cx, |list, cx| list.start_search(window, cx));
            }))
            .on_action(cx.listener(Self::on_show_folders))
            .on_action(cx.listener(Self::on_show_update))
            .on_action(cx.listener(Self::on_check_for_updates))
            .on_action(cx.listener(Self::on_install_update))
            .on_action(cx.listener(Self::on_sign_in_again))
            .child(content)
            .children(self.update_card(window, cx))
            .children(self.error_pill(window, cx))
            .children(pointer_menu(window, cx));
        self.side_buttons(pane, cx)
    }
}
