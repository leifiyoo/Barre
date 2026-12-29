use barre_core::protocol::{AccountId, Command, Event, Settings};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Styled, Subscription,
    Window, div,
};
use gpui_base::TextSelection;
use gpui_component::WindowExt;

use super::Shell;
use crate::command::{Chosen, CommandSearch, Target};
use crate::keys;
use crate::layout::lights;
use crate::lock::LockScreen;
use crate::lock::ask_passphrase;
use crate::reader::click_link;
use crate::settings::{Section, SettingsEvent, SettingsPane};
use crate::setup::{Setup, SetupDone};
use crate::theme::ActiveLook;
use crate::tour::Round;
use crate::ui::drag_area;

/// What fills the window. Settings and setup replace the three panes.
pub enum Page {
    Mail,
    /// With what listens to it, which ends when the page closes.
    Settings(Entity<SettingsPane>, #[allow(dead_code)] Subscription),
    Setup(Entity<Setup>, #[allow(dead_code)] Subscription),
    /// The stored mail cannot be opened.
    Broken {
        reason: String,
        /// The engine is looking at it again.
        trying: bool,
    },
}

impl Shell {
    pub(super) fn shows_mail(&self) -> bool {
        self.lock.is_none() && matches!(self.page, Page::Mail) && !self.asking()
    }

    pub(super) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let alone = match (&self.lock, &self.page) {
            (Some(lock), _) => lock.clone().into_any_element(),
            (None, Page::Mail) => return self.mail(window, cx),
            (None, Page::Settings(page, _)) => return page.clone().into_any_element(),
            (None, Page::Setup(page, _)) => page.clone().into_any_element(),
            (None, Page::Broken { reason, trying }) => Self::broken(reason, *trying, cx),
        };
        // Setup lies on the light, which starts at the very top. It leaves the room
        // for the buttons of macOS itself.
        let own_room = self.lock.is_none() && matches!(self.page, Page::Setup(..));
        div()
            .size_full()
            .overflow_hidden()
            .bg(cx.look().canvas)
            .when(!own_room, |page| page.pt(lights(window)))
            .relative()
            .child(alone)
            .child(
                drag_area("page-top")
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(lights(window)),
            )
            .into_any_element()
    }

    pub(super) fn show_mail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.page = Page::Mail;
        window.focus(&self.focus, cx);
        self.focus_tour(window, cx);
        cx.notify();
    }

    /// Puts what is being written into the drafts.
    fn put_away_composer(&mut self, cx: &mut Context<Self>) {
        if let Some(writing) = self.writing.take() {
            writing
                .composer
                .update(cx, |composer, cx| composer.close(cx));
        }
    }

    pub(super) fn open_settings(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let model = self.model.clone();
        let page = cx.new(|cx| SettingsPane::new(model, section, cx));
        let events = cx.subscribe_in(&page, window, |this, _, event, window, cx| match event {
            SettingsEvent::AddAccount => this.open_setup(window, cx),
            SettingsEvent::Close => this.show_mail(window, cx),
        });
        self.page = Page::Settings(page, events);
        cx.notify();
    }

    /// Leaves the mail for a page of the settings.
    pub(super) fn go_to_settings(
        &mut self,
        section: Section,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shows_mail() {
            self.folders_open = false;
            self.put_away_composer(cx);
            self.open_settings(section, window, cx);
            window.focus(&self.focus, cx);
        }
    }

    pub fn open_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let page = cx.new(|cx| Setup::new(model, window, cx));
        self.show_setup(page, window, cx);
    }

    pub(super) fn on_sign_in_again(
        &mut self,
        again: &keys::SignInAgain,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.shows_mail() {
            self.put_away_composer(cx);
            let (model, id) = (self.model.clone(), AccountId(again.account));
            let page = cx.new(|cx| Setup::again(model, id, window, cx));
            self.show_setup(page, window, cx);
        }
    }

    fn show_setup(&mut self, page: Entity<Setup>, window: &mut Window, cx: &mut Context<Self>) {
        let done = cx.subscribe_in(&page, window, |this, _, done: &SetupDone, window, cx| {
            this.show_mail(window, cx);
            if done.first {
                this.start_tour(Round::First, window, cx);
            }
        });
        self.page = Page::Setup(page, done);
        cx.notify();
    }

    /// Without an account there is nothing else to show.
    pub(super) fn accounts_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let none = model.greeted && model.accounts.is_empty();
        if model.greeted && !none {
            self.raise_curtain();
        }
        match &self.page {
            Page::Setup(setup, _) => {
                let setup = setup.clone();
                setup.update(cx, |setup, cx| setup.accounts_changed(cx));
            }
            _ if none => {
                self.open_setup(window, cx);
                self.first_start(window, cx);
                self.raise_curtain();
            }
            // It could be opened now.
            Page::Broken { .. } => self.show_mail(window, cx),
            _ => {}
        }
    }

    /// Closes settings or setup, a step at a time. False if mail is shown.
    pub(super) fn close_page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.lock.is_none() && self.back_in_tour(window, cx) {
            return true;
        }
        match &self.page {
            Page::Mail => return self.lock.is_some(),
            Page::Settings(page, _) => {
                let page = page.clone();
                if !page.update(cx, |page, cx| page.back(cx)) {
                    self.show_mail(window, cx);
                }
            }
            Page::Setup(page, _) => {
                let page = page.clone();
                page.update(cx, |page, cx| page.back(cx));
            }
            Page::Broken { .. } => {}
        }
        true
    }

    /// Locks, or asks for a passphrase if there is none yet.
    pub(super) fn on_lock(&mut self, _: &keys::Lock, window: &mut Window, cx: &mut Context<Self>) {
        if self.lock.is_some() || matches!(self.page, Page::Broken { .. }) {
            return;
        }
        if self.model.read(cx).settings.app_lock {
            self.lock_now(window, cx);
        } else {
            ask_passphrase(&self.model, window, cx);
        }
    }

    pub(crate) fn lock_when(
        &mut self,
        when: impl FnOnce(&Settings) -> bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // There is no mail on that page, and a lock would hide the way out.
        let broken = matches!(self.page, Page::Broken { .. });
        if self.lock.is_none() && !broken && when(&self.model.read(cx).settings) {
            self.lock_now(window, cx);
        }
    }

    fn lock_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Before the lock, while the database can still take the draft.
        self.put_away_composer(cx);
        self.model.read(cx).send(Command::Lock);
        // The engine may be busy. The mail must be gone from the screen now.
        self.take(Event::Locked, None, window, cx);
    }

    /// Drops everything that shows or holds mail. Does nothing the second time,
    /// when the engine has locked too.
    pub(super) fn cover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.lock.is_some() {
            return;
        }
        self.notices.clear();
        TextSelection::clear(window, cx);
        window.close_all_dialogs(cx);
        self.put_away_composer(cx);
        self.sending.clear();
        self.answer_later = None;
        self.finding_draft = None;
        self.hide_undo(cx);
        self.hide_error(cx);
        self.folders_open = false;
        self.page = Page::Mail;
        self.list.update(cx, |list, cx| list.end_search(window, cx));
        let model = self.model.clone();
        self.lock = Some(cx.new(|cx| LockScreen::new(model, window, cx)));
        cx.notify();
    }

    /// Everything is being deleted. Nothing of it may come back.
    pub(super) fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.notices.clear();
        TextSelection::clear(window, cx);
        window.close_all_dialogs(cx);
        // Not saved, unlike anywhere else.
        self.writing = None;
        self.sending.clear();
        self.answer_later = None;
        self.finding_draft = None;
        self.hide_undo(cx);
        self.list.update(cx, |list, cx| list.end_search(window, cx));
        self.restyle(window, cx);
        self.uncover(window, cx);
    }

    pub(super) fn uncover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.lock = None;
        self.show_mail(window, cx);
    }

    pub(super) fn on_search_all(
        &mut self,
        _: &keys::SearchAll,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.shows_mail() || window.has_active_dialog(cx) {
            return;
        }
        // What is found belongs to the mail.
        self.show_mail(window, cx);
        let model = self.model.clone();
        let search = cx.new(|cx| CommandSearch::new(model, window, cx));
        self.search = Some(
            cx.subscribe_in(&search, window, |this, _, chosen, window, cx| {
                this.run(chosen, window, cx);
            }),
        );
        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .close_button(false)
                .w(cx.look().size(560.0))
                .bg(cx.look().pane())
                .p_0()
                .child(search.clone())
        });
    }

    fn run(&mut self, Chosen(target): &Chosen, window: &mut Window, cx: &mut Context<Self>) {
        window.close_all_dialogs(cx);
        window.focus(&self.focus, cx);
        match target.clone() {
            Target::Action(action) => window.dispatch_action(action(), cx),
            Target::MoveTo(folder) => self.model.update(cx, |model, cx| {
                model.move_to(folder);
                cx.notify();
            }),
            Target::Show(view) => self.model.update(cx, |model, cx| {
                model.show(view);
                cx.notify();
            }),
            Target::Link(link) => {
                let confirm = self.model.read(cx).settings.confirm_links;
                click_link(&link, confirm, window, cx);
            }
            Target::Open(id) => self.model.update(cx, |model, cx| {
                model.open(id);
                cx.notify();
            }),
        }
    }
}

/// The surface that something is read or written on.
pub fn sheet(cx: &gpui::App) -> gpui::Div {
    div()
        .size_full()
        .rounded(crate::layout::sheet_round())
        .overflow_hidden()
        .bg(cx.look().canvas)
}
