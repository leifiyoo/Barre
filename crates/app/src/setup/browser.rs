//! Signing in on the page of Google or Microsoft.

use barre_core::protocol::{Command, NewLogin, Service};
use barre_core::providers::{Provider, is_client_id};
use barre_i18n::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window};
use gpui_component::{Disableable, Icon, h_flex};

use super::{Setup, Step};
use crate::reader::open_link;
use crate::settings::{change, quiet};
use crate::theme::IconName;
use crate::ui::{field, wide_button};

const CLIENT_GUIDE: &str = "https://github.com/leifiyoo/Barre/blob/main/docs/providers/outlook.md";

fn label(service: Service) -> &'static str {
    match service {
        Service::Google => t("Sign in with Google"),
        Service::Microsoft => t("Sign in with Microsoft"),
    }
}

impl Setup {
    /// There is no client for the only way in yet. Microsoft does not take
    /// passwords from mail programs any more, so the user brings their own.
    pub(super) fn cannot_sign_in(&self) -> bool {
        self.browser.is_none() && self.theirs == Some(Service::Microsoft)
    }

    /// Asks for the client ID, which is needed once.
    pub(super) fn client_step(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let why = t(
            "Outlook takes no app passwords. Sign in with a free Microsoft client ID of \
                   your own. You create it once.",
        );
        let field = field(&self.client, t("Application (client) ID"), cx);
        let main = wide_button("sign-in", label(Service::Microsoft))
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)));
        let guide = Self::quiet_button("client-guide", t("How to get the ID"))
            .icon(Icon::new(IconName::External))
            .on_click(|_, _, cx| open_link(CLIENT_GUIDE, cx));
        vec![
            quiet(why, cx).text_center().into_any_element(),
            field.into_any_element(),
            main.into_any_element(),
            guide.into_any_element(),
        ]
    }

    /// Keeps the client ID and signs in with it.
    pub(super) fn with_own_client(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.client.read(cx).value().trim().to_owned();
        if !is_client_id(&id) {
            self.error =
                Some(t("A client ID looks like 00000000-0000-0000-0000-000000000000.").into());
            return;
        }
        change(&self.model, cx, |settings| {
            settings.microsoft_client_id = id
        });
        self.offered = self.model.read(cx).browser_services();
        self.sign_in_with(Service::Microsoft, cx);
        self.focus_step(window, cx);
    }

    /// A typing mistake in the ID shows only on Microsoft's page.
    fn change_client(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.browser = None;
        self.error = None;
        self.focus_step(window, cx);
        cx.notify();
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
        let main = wide_button("sign-in", label(service))
            .loading(self.waiting)
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
            .into_any_element();
        if self.waiting {
            return vec![main, self.while_waiting(cx)];
        }
        // Google still has app passwords.
        let password = (service == Service::Google || self.theirs.is_none()).then(|| {
            let label = match self.provider {
                Provider::Gmail => t("Use an app password"),
                _ => t("Use a password"),
            };
            Self::quiet_button("use-password", label)
                .on_click(cx.listener(|this, _, window, cx| this.use_password(window, cx)))
                .into_any_element()
        });
        let own = !self.model.read(cx).settings.microsoft_client_id.is_empty();
        let client = (service == Service::Microsoft && own).then(|| {
            Self::quiet_button("change-client", t("Change client ID"))
                .on_click(cx.listener(|this, _, window, cx| this.change_client(window, cx)))
                .into_any_element()
        });
        [main].into_iter().chain(password).chain(client).collect()
    }

    pub(super) fn focus_step(&self, window: &mut Window, cx: &mut Context<Self>) {
        match self.browser {
            Some(_) => self.focus.focus(window, cx),
            None if self.cannot_sign_in() => {
                self.client.update(cx, |field, cx| field.focus(window, cx));
            }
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
        let again = Self::quiet_button("open-again", t("Open the page again"))
            .icon(Icon::new(IconName::External))
            .disabled(page.is_none())
            .on_click(move |_, _, cx| {
                if let Some(page) = &page {
                    open_link(page, cx);
                }
            });
        let cancel = Self::quiet_button("cancel-sign-in", t("Cancel")).on_click(cx.listener(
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
            .child(quiet(t("Continue in your browser."), cx))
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
