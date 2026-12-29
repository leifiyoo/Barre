//! Asks once whether Barre may be counted, and reports once a day if so.

use barre_core::statistics;
use barre_core::update::Web;
use barre_i18n::t;
use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Task, Window, div, px,
};
use gpui_component::{h_flex, v_flex};

use super::Shell;
use super::pages::Page;
use crate::args::Args;
use crate::demo::DemoState;
use crate::model::Model;
use crate::motion;
use crate::settings::change;
use crate::theme::ActiveLook;
use crate::ui::{primary_button, quiet_button};

pub struct Statistics {
    /// `None` for invented mail, in tests and in builds that were told none.
    address: Option<&'static str>,
    /// One report at a time.
    sending: Option<Task<()>>,
}

impl Statistics {
    pub fn new(args: &Args, model: &Entity<Model>, cx: &mut Context<Shell>) -> Self {
        let invented = args.demo || cfg!(test);
        let address = statistics::address().filter(|_| !invented);
        // Invented mail shows the question only to look at it.
        let offered = address.is_some() || (invented && args.state == DemoState::Statistics);
        model.update(cx, |model, _| model.statistics = offered);
        Self {
            address,
            sending: None,
        }
    }
}

impl Shell {
    pub(super) fn report_statistics(&mut self, cx: &mut Context<Self>) {
        let Some(address) = self.statistics.address else {
            return;
        };
        let settings = &self.model.read(cx).settings;
        // A locked Barre could not remember that it reported.
        if settings.share_statistics != Some(true)
            || self.lock.is_some()
            || self.statistics.sending.is_some()
        {
            return;
        }
        let today = statistics::today();
        let Some(due) = statistics::due(&settings.statistics_sent, today) else {
            return;
        };
        let language = barre_i18n::current().code();
        let sent = cx
            .background_spawn(async move { statistics::send(&Web::new(), address, language, due) });
        self.statistics.sending = Some(cx.spawn(async move |this, cx| {
            let sent = sent.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.statistics.sending = None;
                if sent {
                    change(&this.model, cx, |settings| {
                        settings.statistics_sent = today.to_string();
                    });
                }
            });
        }));
    }

    /// The question, until it was answered once. It waits for the mail to be on
    /// screen and for the card about a new version to be gone.
    pub(super) fn statistics_card(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let model = self.model.read(cx);
        let asks = model.statistics
            && model.settings.share_statistics.is_none()
            && !model.accounts.is_empty()
            && model.update.waiting().is_none()
            && self.lock.is_none()
            && self.curtain.is_none()
            && self.writing.is_none()
            && matches!(self.page, Page::Mail);
        let ((), part) = motion::staying("statistics-card-here", asks.then_some(()), window, cx)?;
        let title = t("Share anonymous statistics?");
        let note = t("Version, system, language and country. No mail, no ID.");
        let answer = |share: bool| {
            cx.listener(move |this: &mut Self, _, _, cx| {
                change(&this.model, cx, |settings| {
                    settings.share_statistics = Some(share);
                });
            })
        };
        let words = v_flex().px_3().pt_2().child(title).child(
            div()
                .text_color(look.ink_secondary)
                .text_size(look.text_small())
                .child(note),
        );
        let buttons = h_flex()
            .gap_2()
            .justify_end()
            .child(named(
                "statistics-no",
                quiet_button("statistics-no", t("No thanks")).on_click(answer(false)),
            ))
            .child(named(
                "statistics-share",
                primary_button("statistics-share", t("Share")).on_click(answer(true)),
            ));
        let card = v_flex()
            .id("statistics-card")
            .debug_selector(|| "statistics-card".into())
            .role(Role::Group)
            .aria_label(title)
            .occlude()
            .w(look.size(320.0))
            .gap_3()
            .p_2()
            // The radius of the buttons and the space around them.
            .rounded(px(24.0))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .text_size(look.text())
            .child(words)
            .child(buttons);
        Some(
            div()
                .absolute()
                .bottom(px(16.0))
                .right(px(16.0))
                .child(motion::risen(card, part)),
        )
    }
}

/// Lets tests find a button.
fn named(name: &'static str, button: impl IntoElement) -> impl IntoElement {
    div().debug_selector(move || name.into()).child(button)
}

#[cfg(test)]
mod tests {
    use gpui::{Modifiers, TestAppContext};

    use super::super::tests::open;
    use super::*;

    fn answered(button: &'static str, share: bool, cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        assert!(cx.debug_bounds("statistics-card").is_none());
        cx.update(|_, cx| {
            let model = shell.read(cx).model.clone();
            model.update(cx, |model, cx| {
                model.statistics = true;
                cx.notify();
            });
        });
        cx.run_until_parked();
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        assert!(cx.debug_bounds("statistics-card").is_some());
        let at = cx.debug_bounds(button).expect("the button").center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        let chosen = shell.read_with(cx, |shell, cx| {
            shell.model.read(cx).settings.share_statistics
        });
        assert_eq!(chosen, Some(share));
    }

    #[gpui::test]
    fn a_yes_is_kept(cx: &mut TestAppContext) {
        answered("statistics-share", true, cx);
    }

    #[gpui::test]
    fn a_no_is_kept_too(cx: &mut TestAppContext) {
        answered("statistics-no", false, cx);
    }
}
