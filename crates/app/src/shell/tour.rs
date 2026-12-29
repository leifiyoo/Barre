//! When the questions come, and what happens around them.

use gpui::{AnyElement, AppContext, Context, Entity, IntoElement, Subscription, Window};

use super::Shell;
use super::pages::Page;
use crate::keys;
use crate::tour::{Round, Tour, TourEvent};

#[derive(Default)]
pub struct Asking {
    /// Lies over the mail. It stays while another account is added.
    open: Option<(Entity<Tour>, Subscription)>,
    /// Whether to ask for the yes to statistics is decided once.
    consent_asked: bool,
}

impl Shell {
    pub(super) fn asking(&self) -> bool {
        self.tour.open.is_some()
    }

    /// Not while it lifts away.
    pub(super) fn tour_is_up(&self, cx: &Context<Self>) -> bool {
        let tour = self.tour.open.as_ref();
        tour.is_some_and(|(tour, _)| !tour.read(cx).is_leaving())
    }

    pub fn start_tour(&mut self, round: Round, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let tour = cx.new(|cx| Tour::new(model, round, window, cx));
        if tour.read(cx).is_empty() {
            return;
        }
        let done = cx.subscribe_in(&tour, window, |this, _, event, window, cx| match event {
            TourEvent::AddAccount => this.open_setup(window, cx),
            TourEvent::Closed => {
                this.tour.open = None;
                window.focus(&this.focus, cx);
                cx.notify();
            }
        });
        // The questions include that one.
        self.tour.consent_asked = true;
        self.folders_open = false;
        self.tour.open = Some((tour, done));
        cx.notify();
    }

    /// Whoever used Barre before there were questions is asked the one that needs a
    /// yes, once mail is on screen.
    pub(crate) fn ask_consent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let ready = !self.tour.consent_asked
            && model.statistics
            && model.settings.share_statistics.is_none()
            && !model.accounts.is_empty()
            && model.loaded
            && self.lock.is_none()
            && self.curtain.is_none()
            && self.writing.is_none()
            && matches!(self.page, Page::Mail);
        if ready {
            self.start_tour(Round::Consent, window, cx);
        }
    }

    pub(super) fn on_set_up(
        &mut self,
        _: &keys::SetUp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lock.is_none() {
            self.show_mail(window, cx);
            self.start_tour(Round::Again, window, cx);
        }
    }

    pub(super) fn focus_tour(&self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((tour, _)) = &self.tour.open {
            tour.update(cx, |tour, cx| tour.focus(window, cx));
        }
    }

    /// True if the questions took the step back.
    pub(super) fn back_in_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        match &self.tour.open {
            Some((tour, _)) if matches!(self.page, Page::Mail) => {
                tour.update(cx, |tour, cx| tour.back(window, cx));
                true
            }
            _ => false,
        }
    }

    pub(super) fn tour_layer(&self) -> Option<AnyElement> {
        let (tour, _) = self.tour.open.as_ref()?;
        let shown = self.lock.is_none() && matches!(self.page, Page::Mail);
        shown.then(|| tour.clone().into_any_element())
    }
}
