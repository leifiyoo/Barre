//! Adding an account, one question at a time.

mod answers;
mod browser;
mod certificate;
mod page;
mod provider;
mod servers;
mod steps;
#[cfg(test)]
mod tests;

use barre_core::protocol::{
    AccountId, Command, NewAccount, NewLogin, PinnedCertificate, Servers, Service,
};
use barre_core::providers::Provider;
use barre_core::secrecy::SecretString;
use gpui::{AppContext, Context, Entity, EventEmitter, FocusHandle, Subscription, Window};
use gpui_component::input::{InputEvent, InputState};

use crate::composer::is_address;
use crate::lock::PassphraseForm;
use crate::model::Model;
use crate::settings::change;
use servers::ServerForm;

/// Only Windows lets the program say that it can be the mail app. The tests walk
/// through the step on every system.
const OFFERS_MAIL_APP: bool = cfg!(any(windows, test));

enum Step {
    Address,
    SignIn,
    /// Only after the first account.
    Passphrase(Entity<PassphraseForm>),
    /// Asked once, because it is a connection the user did not start.
    Updates,
    /// The last one: whether mail links of Windows open in Barre.
    MailApp,
}

pub struct SetupDone;

pub struct Setup {
    model: Entity<Model>,
    step: Step,
    /// The account whose sign-in expired, instead of a new one.
    again: Option<AccountId>,
    /// There is mail to go back to.
    can_leave: bool,
    /// Has the focus while there is no field, so that Enter works.
    focus: FocusHandle,
    address: Entity<InputState>,
    /// Kept after a failed try, so that a typing mistake can be fixed.
    password: Entity<InputState>,
    /// The app that the user registered at Microsoft.
    client: Entity<InputState>,
    provider: Provider,
    /// Those that this build can sign in to with the browser.
    offered: Vec<Service>,
    /// Whose servers the account is at, if Barre knows.
    theirs: Option<Service>,
    /// Signing in there instead of with a password.
    browser: Option<Service>,
    /// The page that is open in the browser.
    page: Option<String>,
    servers: Option<Entity<ServerForm>>,
    /// Certificates that the user accepted for this account.
    pins: Vec<PinnedCertificate>,
    /// Waiting for the answer of the provider.
    waiting: bool,
    error: Option<String>,
    _address: Subscription,
    _client: Subscription,
    _password: Option<Subscription>,
    _form: Option<Subscription>,
}

impl EventEmitter<SetupDone> for Setup {}

impl Setup {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let address = cx.new(|cx| InputState::new(window, cx).placeholder("name@example.com"));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        address.update(cx, |field, cx| field.focus(window, cx));
        let own = model.read(cx).settings.microsoft_client_id.clone();
        let client = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Application (client) ID")
                .default_value(own)
        });
        Self {
            _client: cx.subscribe_in(&client, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.go_on(window, cx);
                }
            }),
            client,
            _address: cx.subscribe_in(&address, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.go_on(window, cx);
                }
            }),
            _password: None,
            can_leave: !model.read(cx).accounts.is_empty(),
            offered: model.read(cx).browser_services(),
            model,
            again: None,
            step: Step::Address,
            focus: cx.focus_handle(),
            address,
            password,
            provider: Provider::Other,
            theirs: None,
            browser: None,
            page: None,
            servers: None,
            pins: Vec::new(),
            waiting: false,
            error: None,
            _form: None,
        }
    }

    /// Signs in to an account that is already here.
    pub fn again(
        model: Entity<Model>,
        id: AccountId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let address = model.read(cx).addresses_of(id).into_iter().next();
        let address = address.map(|address| address.email).unwrap_or_default();
        let mut setup = Self::new(model, window, cx);
        setup.again = Some(id);
        setup.provider = Provider::of(&address);
        let account = setup.model.read(cx).account_of(&address);
        let theirs = account.and_then(|account| account.service);
        setup.know(theirs);
        setup.step = Step::SignIn;
        setup
            .address
            .update(cx, |field, cx| field.set_value(address, window, cx));
        setup.new_password_field(window, cx);
        setup.focus_step(window, cx);
        setup
    }

    /// The main button of the step.
    fn go_on(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        match self.step {
            Step::Address => {
                let address = self.address.read(cx).value().trim().to_owned();
                let known = self.model.read(cx).account_of(&address).is_some();
                if !is_address(&address) {
                    self.error = Some("Enter an address like name@example.com.".into());
                } else if known {
                    self.error = Some("You already added this account.".into());
                } else {
                    self.provider = Provider::of(&address);
                    self.know(self.provider.service());
                    self.step = Step::SignIn;
                    self.new_password_field(window, cx);
                    self.focus_step(window, cx);
                }
            }
            Step::SignIn if self.cannot_sign_in() => self.with_own_client(window, cx),
            Step::SignIn => match self.browser {
                Some(service) => self.sign_in_with(service, cx),
                None => self.with_password(cx),
            },
            Step::Passphrase(_) | Step::Updates | Step::MailApp => {}
        }
        cx.notify();
    }

    fn new_password_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.provider.password_name();
        self.password = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder(name));
        self._password =
            Some(
                cx.subscribe_in(&self.password, window, |this, _, event, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.go_on(window, cx);
                    }
                }),
            );
    }

    fn know(&mut self, theirs: Option<Service>) {
        self.theirs = theirs;
        self.browser = theirs.filter(|service| self.offered.contains(service));
    }

    fn with_password(&mut self, cx: &mut Context<Self>) {
        let password = self.password.read(cx).value();
        if password.is_empty() {
            self.error = Some("Enter your password.".into());
            return;
        }
        let servers = self.servers.as_ref().map(|form| form.read(cx).read(cx));
        match servers.transpose() {
            Ok(servers) => {
                let login = NewLogin::Password(SecretString::from(password.to_string()));
                self.sign_in(login, servers, cx);
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn sign_in(&mut self, login: NewLogin, servers: Option<Servers>, cx: &mut Context<Self>) {
        if self.waiting {
            return;
        }
        self.waiting = true;
        if let Some(id) = self.again {
            self.model.read(cx).send(Command::SignIn(id, login));
            return;
        }
        let address = self.address.read(cx).value().trim().to_owned();
        self.model.read(cx).send(Command::AddAccount(NewAccount {
            address,
            login,
            servers,
            pins: self.pins.clone(),
        }));
    }

    fn after_passphrase(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if !model.updates || model.settings.check_updates.is_some() {
            return self.offer_mail_app(cx);
        }
        self.step = Step::Updates;
        cx.notify();
    }

    fn check_updates(&mut self, on: bool, cx: &mut Context<Self>) {
        change(&self.model, cx, |settings| {
            settings.check_updates = Some(on)
        });
        self.offer_mail_app(cx);
    }

    /// Not in the demo, which must leave nothing behind.
    fn offer_mail_app(&mut self, cx: &mut Context<Self>) {
        if !self.model.read(cx).real || !OFFERS_MAIL_APP {
            cx.emit(SetupDone);
            return;
        }
        self.step = Step::MailApp;
        cx.notify();
    }

    /// One step back. Leaves on the first one, if there is mail to go back to.
    pub fn back(&mut self, cx: &mut Context<Self>) {
        if self.waiting {
            self.model.read(cx).send(Command::StopAdding);
        }
        match self.step {
            Step::SignIn if self.again.is_some() => cx.emit(SetupDone),
            Step::SignIn => {
                self.step = Step::Address;
                self.browser = None;
                self.page = None;
                self.servers = None;
                self.pins.clear();
                self.waiting = false;
                self.error = None;
            }
            Step::Address if self.can_leave => cx.emit(SetupDone),
            Step::Address | Step::Passphrase(_) | Step::Updates | Step::MailApp => {}
        }
        cx.notify();
    }
}
