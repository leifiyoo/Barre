//! Signing in on the page of Google or Microsoft.

use barre_core::protocol::{Command, NewLogin, Service};
use barre_core::providers::Provider;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window};
use gpui_component::{Disableable, Icon, h_flex};

use super::{Setup, Step};
use crate::reader::open_link;
use crate::settings::quiet;
use crate::theme::IconName;
use crate::ui::primary_button;

fn label(service: Service) -> &'static str {
    match service {
        Service::Google => "Sign in with Google",
        Service::Microsoft => "Sign in with Microsoft",
    }
}

impl Setup {
    /// This build has no client for the only way in. Microsoft does not take
    /// passwords from mail programs any more.
    pub(super) fn cannot_sign_in(&self) -> bool {
        self.browser.is_none() && self.theirs == Some(Service::Microsoft)
    }

    pub(super) fn sign_in_with(&mut self, service: Service, cx: &mut Context<Self>) {
        if self.waiting {
            return;
        }
        self.browser = Some(service);
        self.page = None;
        self.sign_in(NewLogin::Browser(service), None, cx);
    }

    /// The engine waits for an answer to this page.
    pub fn open_page(&mut self, page: &str, cx: &mut Context<Self>) {
        // It may come after the user gave up.
        if self.waiting && self.browser.is_some() {
            open_link(page, cx);
            self.page = Some(page.to_owned());
            cx.notify();
        }
    }

    /// Stops the wait and stays on the step.
    pub(super) fn stop_waiting(&mut self, cx: &mut Context<Self>) {
        self.model.read(cx).send(Command::StopAdding);
        self.waiting = false;
        self.page = None;
        cx.notify();
    }

    /// The step when the browser does the sign-in.
    pub(super) fn browser_step(&self, service: Service, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let main = primary_button("sign-in", label(service))
            .w_full()
            .loading(self.waiting)
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
            .into_any_element();
        if self.waiting {
            return vec![main, self.while_waiting(cx)];
        }
        // Google still has app passwords.
        let password = (service == Service::Google || self.theirs.is_none()).then(|| {
            let label = match self.provider {
                Provider::Gmail => "Use an app password",
                _ => "Use a password",
            };
            Self::quiet_button("use-password", label)
                .on_click(cx.listener(|this, _, window, cx| this.use_password(window, cx)))
                .into_any_element()
        });
        [main].into_iter().chain(password).collect()
    }

    pub(super) fn focus_step(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.browser {
            Some(_) => self.focus.focus(window, cx),
            None => self
                .password
                .update(cx, |field, cx| field.focus(window, cx)),
        }
    }

    fn use_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.browser = None;
        self.error = None;
        self.focus_step(window, cx);
        cx.notify();
    }

    fn while_waiting(&self, cx: &mut Context<Self>) -> AnyElement {
        let page = self.page.clone();
        let again = Self::quiet_button("open-again", "Open the page again")
            .icon(Icon::new(IconName::External))
            .disabled(page.is_none())
            .on_click(move |_, _, cx| {
                if let Some(page) = &page {
                    open_link(page, cx);
                }
            });
        let cancel = Self::quiet_button("cancel-sign-in", "Cancel").on_click(cx.listener(
            |this, _, window, cx| {
                this.stop_waiting(cx);
                // The button that had it is gone.
                this.focus_step(window, cx);
            },
        ));
        gpui_component::v_flex()
            .w_full()
            .gap_3()
            .items_center()
            .child(quiet("Continue in your browser.", cx))
            .child(h_flex().gap_2().child(again).child(cancel))
            .into_any_element()
    }

    /// For a domain that Barre does not know: many companies are at one of these.
    pub(super) fn other_services(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let known = self.provider != Provider::Other || self.again.is_some();
        if known || self.offered.is_empty() || !matches!(self.step, Step::SignIn) {
            return None;
        }
        let links = self.offered.iter().map(|&service| {
            Self::quiet_button(service.name(), label(service))
                .disabled(self.waiting)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.error = None;
                    this.sign_in_with(service, cx);
                    this.focus_step(window, cx);
                    cx.notify();
                }))
        });
        let row = h_flex().flex_wrap().justify_center().gap_2();
        Some(row.children(links).into_any_element())
    }
}
