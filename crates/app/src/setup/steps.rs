//! What each step shows.

use barre_core::providers::Provider;
use gpui::{AnyElement, Context, IntoElement, Styled};
use gpui_component::Icon;
use gpui_component::button::Button;

use super::{Setup, SetupDone, Step};
use crate::reader::open_link;
use crate::settings::{choose_mail_app, quiet};
use crate::theme::IconName;
use crate::ui::{field, quiet_button, wide_button};

impl Setup {
    /// The title of the step and what is below it.
    pub(super) fn parts(
        &self,
        cx: &mut Context<Self>,
    ) -> (String, Option<&'static str>, Vec<AnyElement>) {
        match &self.step {
            Step::Address => {
                let field = field(&self.address, "Your email address", cx);
                let next = wide_button("continue", "Continue")
                    .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)));
                let parts = vec![field.into_any_element(), next.into_any_element()];
                (
                    "Add your email".to_owned(),
                    Some("Your mail goes straight from your provider to you."),
                    parts,
                )
            }
            Step::SignIn => {
                let title = self.address.read(cx).value().trim().to_owned();
                (title, None, self.sign_in_step(cx))
            }
            Step::Updates => {
                let yes = wide_button("check-updates", "Check for updates")
                    .on_click(cx.listener(|this, _, _, cx| this.check_updates(true, cx)));
                let no = Self::quiet_button("no-updates", "Not now")
                    .on_click(cx.listener(|this, _, _, cx| this.check_updates(false, cx)));
                let parts = vec![yes.into_any_element(), no.into_any_element()];
                (
                    "Keep Barre up to date?".to_owned(),
                    Some("Barre can look for new versions. You decide when to install one."),
                    parts,
                )
            }
            Step::MailApp => {
                let yes = wide_button("use-barre", "Choose in Windows").on_click(cx.listener(
                    |this, _, _, cx| {
                        choose_mail_app(&this.model, cx);
                        cx.emit(SetupDone);
                    },
                ));
                let no = Self::quiet_button("no-mail-app", "Not now")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SetupDone)));
                let parts = vec![yes.into_any_element(), no.into_any_element()];
                (
                    "Open mail links with Barre?".to_owned(),
                    Some("A click on an email address then writes a mail here."),
                    parts,
                )
            }
            Step::Passphrase(form) => {
                let later = Self::quiet_button("not-now", "Not now")
                    .on_click(cx.listener(|this, _, _, cx| this.after_passphrase(cx)));
                let parts = vec![form.clone().into_any_element(), later.into_any_element()];
                ("Protect Barre with a passphrase".to_owned(), None, parts)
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
        let main = wide_button("sign-in", "Sign in")
            .loading(self.waiting)
            .on_click(cx.listener(|this, _, window, cx| this.go_on(window, cx)))
            .into_any_element();
        let name = self.provider.password_name();
        let field = field(&self.password, name, cx).into_any_element();
        let mut parts = vec![field];
        let before = self.provider.before_sign_in();
        parts.extend(before.map(|text| quiet(text, cx).text_center().into_any_element()));
        parts.extend(self.servers.clone().map(IntoElement::into_any_element));
        parts.push(main);
        if let Some((label, page)) = self.provider.password_page() {
            let open = Self::quiet_button("password-page", label)
                .icon(Icon::new(IconName::External))
                .on_click(move |_, _, cx| open_link(page, cx));
            parts.push(open.into_any_element());
        } else if self.servers.is_none() && self.again.is_none() {
            let open = Self::quiet_button("servers", "Server settings").on_click(cx.listener(
                |this, _, window, cx| {
                    this.show_servers(window, cx);
                    cx.notify();
                },
            ));
            parts.push(open.into_any_element());
            parts.extend(self.other_services(cx));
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
