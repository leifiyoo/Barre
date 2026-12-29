//! What each step shows.

use barre_i18n::t;
use gpui::{AnyElement, Context, IntoElement, Styled, rgb};
use gpui_component::Icon;
use gpui_component::button::Button;

use super::{Setup, Step};
use crate::reader::open_link;
use crate::theme::IconName;
use crate::ui::silk::NIGHT;
use crate::ui::{field, quiet_button, wide_button};

impl Setup {
    /// The title of the step and what is below it.
    pub(super) fn parts(&self, cx: &mut Context<Self>) -> (String, Vec<AnyElement>) {
        match &self.step {
            Step::Address => {
                let field = field(&self.address, t("Your email address"), cx)
                    .rounded_full()
                    .bg(rgb(NIGHT));
                let next = wide_button("continue", t("Continue"))
                    .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)));
                let parts = vec![field.into_any_element(), next.into_any_element()];
                (t("Add email").to_owned(), parts)
            }
            Step::SignIn => {
                let title = self.address.read(cx).value().trim().to_owned();
                (title, self.sign_in_step(cx))
            }
        }
    }

    pub(super) fn quiet_button(id: &'static str, label: &'static str) -> Button {
        quiet_button(id, label)
    }

    fn sign_in_step(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if self.cannot_sign_in() {
            return self.client_step(cx);
        }
        if let Some(service) = self.browser {
            return self.browser_step(service, cx);
        }
        let main = wide_button("sign-in", t("Sign in"))
            .loading(self.waiting)
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
            .into_any_element();
        let name = t(self.provider.password_name());
        let field = field(&self.password, name, cx)
            .rounded_full()
            .bg(rgb(NIGHT))
            .into_any_element();
        let mut parts = vec![field];
        parts.extend(self.servers.clone().map(IntoElement::into_any_element));
        parts.push(main);
        if let Some((label, page)) = self.provider.password_page() {
            let open = Self::quiet_button("password-page", t(label))
                .icon(Icon::new(IconName::External))
                .on_click(move |_, _, cx| open_link(page, cx));
            parts.push(open.into_any_element());
        } else if self.servers.is_none() && self.again.is_none() {
            let open = Self::quiet_button("servers", t("Server settings")).on_click(cx.listener(
                |this, _, window, cx| {
                    this.show_servers(window, cx);
                    cx.notify();
                },
            ));
            parts.push(open.into_any_element());
            parts.extend(self.other_services(cx));
        }
        parts
    }
}
