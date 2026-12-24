//! What each step shows.

use barre_core::providers::Provider;
use gpui::{AnyElement, Context, IntoElement, Styled, px};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::Input;
use gpui_component::{Icon, Sizable};

use super::provider::browser_sign_in;
use super::{Setup, Step};
use crate::reader::open_link;
use crate::settings::quiet;
use crate::theme::IconName;
use crate::ui::primary_button;

impl Setup {
    /// The title of the step and what is below it.
    pub(super) fn parts(&self, cx: &mut Context<Self>) -> (String, Vec<AnyElement>) {
        match &self.step {
            Step::Address => {
                let field = Input::new(&self.address).aria_label("Your email address");
                let next = primary_button("continue", "Continue")
                    .w_full()
                    .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)));
                let parts = vec![field.into_any_element(), next.into_any_element()];
                ("Your email address".to_owned(), parts)
            }
            Step::SignIn => {
                let title = self.address.read(cx).value().trim().to_owned();
                (title, self.sign_in_step(cx))
            }
            Step::Updates => {
                let yes = primary_button("check-updates", "Check for updates")
                    .w_full()
                    .on_click(cx.listener(|this, _, _, cx| this.check_updates(true, cx)));
                let no = Self::quiet_button("no-updates", "Not now")
                    .on_click(cx.listener(|this, _, _, cx| this.check_updates(false, cx)));
                let parts = vec![yes.into_any_element(), no.into_any_element()];
                ("Look for new versions of Barre?".to_owned(), parts)
            }
            Step::Passphrase(form) => {
                let later = Self::quiet_button("not-now", "Not now")
                    .on_click(cx.listener(|this, _, _, cx| this.after_passphrase(cx)));
                let parts = vec![form.clone().into_any_element(), later.into_any_element()];
                ("Protect Barre with a passphrase".to_owned(), parts)
            }
        }
    }

    fn quiet_button(id: &'static str, label: &'static str) -> Button {
        Button::new(id)
            .ghost()
            .small()
            .label(label)
            .rounded(px(999.0))
    }

    fn sign_in_step(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let label = match browser_sign_in(self.provider) {
            Some(label) if !self.with_password => label,
            _ => "Sign in",
        };
        let main = primary_button("sign-in", label)
            .w_full()
            .loading(self.waiting)
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
            .into_any_element();
        if !self.asks_password() {
            let other = (self.provider == Provider::Gmail).then(|| {
                Self::quiet_button("use-password", "Use an app password").on_click(cx.listener(
                    |this, _, window, cx| {
                        this.with_password = true;
                        this.password
                            .update(cx, |field, cx| field.focus(window, cx));
                        cx.notify();
                    },
                ))
            });
            let other = other.map(IntoElement::into_any_element);
            return [main].into_iter().chain(other).collect();
        }
        let page = self.provider.app_password_page();
        let name = self.password_name();
        let field = Input::new(&self.password)
            .aria_label(name)
            .into_any_element();
        let mut parts = vec![field];
        parts.extend(self.servers.clone().map(IntoElement::into_any_element));
        parts.push(main);
        if let Some(page) = page {
            let create = Self::quiet_button("create-password", "Create app password")
                .icon(Icon::new(IconName::External))
                .on_click(move |_, _, cx| open_link(page, cx));
            parts.push(create.into_any_element());
        } else if self.servers.is_none() && self.again.is_none() {
            let open = Self::quiet_button("servers", "Server settings").on_click(cx.listener(
                |this, _, window, cx| {
                    this.show_servers(window, cx);
                    cx.notify();
                },
            ));
            parts.push(open.into_any_element());
            if self.provider != Provider::Other {
                return parts;
            }
            let domain = self.address.read(cx).value();
            let domain = domain.rsplit('@').next().unwrap_or_default().trim();
            let who = format!(
                "To find the mail servers, Barre asks {domain} and a public list by Mozilla. \
                 They see the domain, not your address."
            );
            parts.push(quiet(who, cx).text_center().into_any_element());
        }
        parts
    }
}
