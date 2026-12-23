//! Adding an account, one question at a time.

mod provider;
mod servers;
#[cfg(test)]
mod tests;

use barre_core::protocol::{AccountId, AccountState, Command, NewAccount, NewLogin, Servers};
use barre_core::secrecy::SecretString;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, Role, StatefulInteractiveElement, Styled, Subscription,
    Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use crate::composer::is_address;
use crate::lock::{PassphraseForm, PassphraseSet};
use crate::model::Model;
use crate::reader::open_link;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{icon_button, primary_button};
use provider::Provider;
use servers::ServerForm;

enum Step {
    Address,
    SignIn,
    /// Only after the first account.
    Passphrase(Entity<PassphraseForm>),
}

pub struct SetupDone;

pub struct Setup {
    model: Entity<Model>,
    step: Step,
    /// The account whose sign-in expired, instead of a new one.
    again: Option<AccountId>,
    /// There is mail to go back to.
    can_leave: bool,
    address: Entity<InputState>,
    /// Kept after a failed try, so that a typing mistake can be fixed.
    password: Entity<InputState>,
    provider: Provider,
    /// Gmail with an app password instead of the browser.
    with_password: bool,
    servers: Option<Entity<ServerForm>>,
    /// Waiting for the answer of the provider.
    waiting: bool,
    error: Option<String>,
    _address: Subscription,
    _password: Option<Subscription>,
    _form: Option<Subscription>,
}

impl EventEmitter<SetupDone> for Setup {}

impl Setup {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let address = cx.new(|cx| InputState::new(window, cx).placeholder("name@example.com"));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        address.update(cx, |field, cx| field.focus(window, cx));
        Self {
            _address: cx.subscribe_in(&address, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.go_on(window, cx);
                }
            }),
            _password: None,
            can_leave: !model.read(cx).accounts.is_empty(),
            model,
            again: None,
            step: Step::Address,
            address,
            password,
            provider: Provider::Other,
            with_password: false,
            servers: None,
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
        setup.step = Step::SignIn;
        setup
            .address
            .update(cx, |field, cx| field.set_value(address, window, cx));
        setup.new_password_field(window, cx);
        setup
            .password
            .update(cx, |field, cx| field.focus(window, cx));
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
                    self.error = Some("This account is already here.".into());
                } else {
                    self.provider = Provider::of(&address);
                    self.step = Step::SignIn;
                    self.new_password_field(window, cx);
                    if self.asks_password() {
                        self.password
                            .update(cx, |field, cx| field.focus(window, cx));
                    }
                }
            }
            Step::SignIn if self.asks_password() => self.with_password(cx),
            Step::SignIn => self.sign_in(NewLogin::Browser, None, cx),
            Step::Passphrase(_) => {}
        }
        cx.notify();
    }

    fn new_password_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.password_name();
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

    fn password_name(&self) -> &'static str {
        match self.provider.app_password_page() {
            Some(_) => "App password",
            None => "Password",
        }
    }

    fn asks_password(&self) -> bool {
        self.with_password || self.provider.browser_sign_in().is_none()
    }

    fn with_password(&mut self, cx: &mut Context<Self>) {
        let password = self.password.read(cx).value();
        if password.is_empty() {
            self.error = Some("Enter the password.".into());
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
        }));
    }

    /// The engine reported its accounts. Goes on if the new one is there.
    pub fn accounts_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let address = self.address.read(cx).value();
        let model = self.model.read(cx);
        let account = model.account_of(address.trim());
        let ready = account.is_some_and(|account| account.state != AccountState::SignInExpired);
        if !self.waiting || !ready {
            return;
        }
        self.waiting = false;
        if self.can_leave || model.settings.app_lock {
            cx.emit(SetupDone);
            return;
        }
        let model = self.model.clone();
        let form = cx.new(|cx| PassphraseForm::new(model, window, cx));
        self._form = Some(cx.subscribe(&form, |_, _, _: &PassphraseSet, cx| cx.emit(SetupDone)));
        self.step = Step::Passphrase(form);
        cx.notify();
    }

    /// False if this was not about the sign-in.
    pub fn failed(&mut self, reason: &str, cx: &mut Context<Self>) -> bool {
        let about_this = self.waiting;
        if about_this {
            self.waiting = false;
            self.error = Some(reason.to_owned());
            cx.notify();
        }
        about_this
    }

    /// One step back. Leaves on the first one, if there is mail to go back to.
    pub fn back(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::SignIn if self.again.is_some() => cx.emit(SetupDone),
            Step::SignIn => {
                self.step = Step::Address;
                self.with_password = false;
                self.servers = None;
                self.waiting = false;
                self.error = None;
            }
            Step::Address if self.can_leave => cx.emit(SetupDone),
            Step::Address | Step::Passphrase(_) => {}
        }
        cx.notify();
    }

    fn quiet_button(id: &'static str, label: &'static str) -> Button {
        Button::new(id)
            .ghost()
            .small()
            .label(label)
            .rounded(px(999.0))
    }

    fn sign_in_step(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let label = match self.provider.browser_sign_in() {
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
                    let address = this.address.read(cx).value();
                    this.servers = Some(cx.new(|cx| ServerForm::new(&address, window, cx)));
                    cx.notify();
                },
            ));
            parts.push(open.into_any_element());
        }
        parts
    }
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let (title, parts) = match &self.step {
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
            Step::Passphrase(form) => {
                let later = Self::quiet_button("not-now", "Not now")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(SetupDone)));
                let parts = vec![form.clone().into_any_element(), later.into_any_element()];
                ("Protect Barre with a passphrase".to_owned(), parts)
            }
        };
        let can_go_back = match self.step {
            Step::Address => self.can_leave,
            Step::SignIn => true,
            Step::Passphrase(_) => false,
        };
        let error = self.error.clone().map(|error| {
            div()
                .id("setup-error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error)
        });
        v_flex()
            .id("setup")
            .size_full()
            .overflow_y_scroll()
            .text_size(look.text())
            .child(
                h_flex()
                    .h(look.size(52.0))
                    .flex_none()
                    .px_4()
                    .when(can_go_back, |row| {
                        row.child(
                            icon_button("setup-back", IconName::Back, "Back")
                                .small()
                                .on_click(cx.listener(|this, _, _, cx| this.back(cx))),
                        )
                    }),
            )
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .px_6()
                    .pb(look.size(52.0))
                    .child(
                        v_flex()
                            .w_full()
                            .max_w(look.size(400.0))
                            .gap_3()
                            .items_center()
                            .child(
                                Icon::new(IconName::Mark)
                                    .size(look.size(26.0))
                                    .text_color(look.ink),
                            )
                            .child(
                                div()
                                    .max_w_full()
                                    .pb_3()
                                    .truncate()
                                    .text_size(look.size(20.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .children(parts)
                            .children(error),
                    ),
            )
    }
}
