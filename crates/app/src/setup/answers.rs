//! What the engine answers to a sign-in.

use barre_core::protocol::{NotAdded, PinnedCertificate, Service};
use barre_core::providers::NO_PASSWORDS_AT_MICROSOFT;
use barre_i18n::{tf, translate};
use gpui::{AppContext, Context, Window};

use super::servers::ServerForm;
use super::{Setup, SetupDone, Step, certificate};
use crate::lock::{PassphraseForm, PassphraseSet};

impl Setup {
    /// The engine reported its accounts. Goes on if the new one is there.
    pub fn accounts_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.address.read(cx).value();
        let model = self.model.read(cx);
        let account = model.account_of(address.trim());
        let ready = account.is_some_and(|account| !account.state.needs_sign_in());
        if !self.waiting || !ready {
            return;
        }
        self.waiting = false;
        self.page = None;
        if self.can_leave || model.settings.app_lock {
            cx.emit(SetupDone);
            return;
        }
        let model = self.model.clone();
        let form = cx.new(|cx| PassphraseForm::new(model, window, cx));
        self._form = Some(cx.subscribe(&form, |this, _, _: &PassphraseSet, cx| {
            this.offer_mail_app(cx)
        }));
        self.step = Step::Passphrase(form);
        cx.notify();
    }

    /// Shows why the sign-in did not work. What was typed stays.
    pub fn not_added(&mut self, why: NotAdded, window: &mut Window, cx: &mut Context<Self>) {
        if !self.waiting {
            return;
        }
        self.waiting = false;
        self.page = None;
        match why {
            // A company domain turned out to be at Microsoft.
            NotAdded::Reason(reason) if reason == NO_PASSWORDS_AT_MICROSOFT => {
                self.know(Some(Service::Microsoft));
                self.error = self.browser.map(|_| reason);
                self.focus_step(window, cx);
            }
            NotAdded::Reason(reason) => self.error = Some(translate(&reason).into_owned()),
            NotAdded::NoServers(domain) => {
                self.error = Some(tf(
                    "Barre did not find the mail servers of {domain}. Enter them above.",
                    &[("domain", &domain)],
                ));
                self.show_servers(window, cx);
            }
            NotAdded::Certificate(pin) => self.show_certificate(pin, window, cx),
        }
        cx.notify();
    }

    pub(super) fn show_servers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.servers.is_none() {
            let address = self.address.read(cx).value();
            self.servers = Some(cx.new(|cx| ServerForm::new(&address, window, cx)));
        }
    }

    fn show_certificate(
        &mut self,
        pin: PinnedCertificate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The same one for sending. The user said yes to it a moment ago.
        let same = |one: &PinnedCertificate| one.host == pin.host && one.sha256 == pin.sha256;
        if self.pins.iter().any(same) {
            return self.accept(pin, cx);
        }
        let this = cx.entity().downgrade();
        certificate::ask(pin, window, cx, move |pin, cx| {
            // Fails only when the user left the setup.
            let _ = this.update(cx, |this, cx| this.accept(pin, cx));
        });
    }

    pub(super) fn accept(&mut self, pin: PinnedCertificate, cx: &mut Context<Self>) {
        self.pins.retain(|one| !one.is_for(&pin.host, pin.port));
        self.pins.push(pin);
        self.with_password(cx);
        cx.notify();
    }
}
