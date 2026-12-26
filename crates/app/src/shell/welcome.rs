//! When the opening and the tour come: once for a new user, and again on request.

use gpui::{AnyElement, AppContext, Context, IntoElement, Window};

use super::Shell;
use crate::keys;
use crate::settings::change;
use crate::welcome::{IntroDone, Tour, TourDone, open_intro};

impl Shell {
    /// Setup was opened because there is no account at all.
    pub(super) fn first_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.first_setup = true;
        if !self.welcomes || self.model.read(cx).settings.welcomed {
            return;
        }
        // Stored right away, so that it shows once, however Barre is closed.
        change(&self.model, cx, |settings| settings.welcomed = true);
        self.show_intro(false, window, cx);
    }

    /// The first account is set up. The tour comes once.
    pub(super) fn after_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = std::mem::take(&mut self.first_setup);
        let model = self.model.read(cx);
        if first && self.welcomes && !model.settings.toured && !model.accounts.is_empty() {
            self.start_tour(window, cx);
        }
    }

    pub(super) fn on_show_welcome(
        &mut self,
        _: &keys::ShowWelcome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.lock.is_some() {
            return;
        }
        self.drop_voice(cx);
        self.tour = None;
        self.show_mail(window, cx);
        self.show_intro(true, window, cx);
    }

    /// The opening, and after it the tour if `then_tour`.
    fn show_intro(&mut self, then_tour: bool, window: &mut Window, cx: &mut Context<Self>) {
        let opening = open_intro(window, cx);
        self.opening = Some(cx.spawn_in(window, async move |this, cx| {
            let intro = opening.await;
            // Fails only if Barre was closed meanwhile.
            let _ = this.update_in(cx, |this, window, cx| {
                let Some(intro) = intro else {
                    if then_tour {
                        this.start_tour(window, cx);
                    }
                    return;
                };
                let done =
                    cx.subscribe_in(&intro, window, move |this, _, _: &IntroDone, window, cx| {
                        if then_tour {
                            this.start_tour(window, cx);
                        }
                    });
                this.intro = Some(done);
            });
        }));
    }

    pub(super) fn start_tour(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.shows_mail() {
            return;
        }
        change(&self.model, cx, |settings| settings.toured = true);
        let tour = cx.new(|cx| Tour::new(window, cx));
        let done = cx.subscribe_in(&tour, window, |this, _, _: &TourDone, window, cx| {
            this.tour = None;
            window.focus(&this.focus, cx);
            cx.notify();
        });
        self.tour = Some((tour, done));
        cx.notify();
    }

    pub(super) fn tour_layer(&self) -> Option<AnyElement> {
        let (tour, _) = self.tour.as_ref()?;
        Some(tour.clone().into_any_element())
    }
}
