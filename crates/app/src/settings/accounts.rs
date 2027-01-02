use barre_core::protocol::{Account, AccountId, Command, KeepOffline};
use barre_core::providers::Provider;
use barre_i18n::{key, t, tf, tn};
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Task, Window, div, px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_component::{WindowExt, h_flex, v_flex};

use super::logo::LogoSize;
use super::page::{group, heading, picker, quiet, row};
use crate::composer::{not_an_address, parse_recipients};
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::area_menu;
use crate::ui::plain_button;

/// Apple makes the addresses of Hide My Email, and only on its page.
const HIDE_MY_EMAIL: &str = "https://www.icloud.com/icloudplus";

const KEEP: [(&str, KeepOffline); 3] = [
    (key("Last month"), KeepOffline::Month),
    (key("Last year"), KeepOffline::Year),
    (key("Everything"), KeepOffline::Everything),
];

/// The settings of one account. Every change is applied while typing.
pub struct AccountForm {
    model: Entity<Model>,
    pub id: AccountId,
    name: Entity<InputState>,
    sender_name: Entity<InputState>,
    aliases: Entity<InputState>,
    signature: Entity<TextareaState>,
    keep_offline: KeepOffline,
    pub(super) logo: Option<Vec<u8>>,
    pub(super) logo_size: Option<LogoSize>,
    pub(super) logo_error: Option<&'static str>,
    pub(super) choosing: Option<Task<()>>,
    error: Option<String>,
    _changes: [Subscription; 4],
}

/// Aliases without names, or a sentence about the first one that is wrong.
fn read_aliases(text: &str) -> Result<Vec<String>, String> {
    let read = parse_recipients(text).into_iter();
    read.map(|one| match one {
        Ok(alias) => Ok(alias.email),
        Err(entry) => Err(not_an_address(&entry)),
    })
    .collect()
}

impl AccountForm {
    pub fn new(
        model: Entity<Model>,
        account: &Account,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut field =
            |value: String| cx.new(|cx| InputState::new(window, cx).default_value(value));
        let name = field(account.name.clone());
        let sender_name = field(account.sender_name.clone());
        let aliases = field(account.aliases.join(", "));
        let signature = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(4)
                .default_value(account.signature.clone())
        });
        let changed = |this: &mut Self, event: &InputEvent, cx: &mut Context<Self>| {
            if matches!(event, InputEvent::Change) {
                this.save(cx);
            }
        };
        Self {
            _changes: [
                cx.subscribe(&name, move |this, _, event, cx| changed(this, event, cx)),
                cx.subscribe(&sender_name, move |this, _, event, cx| {
                    changed(this, event, cx)
                }),
                cx.subscribe(&aliases, move |this, _, event, cx| changed(this, event, cx)),
                cx.subscribe(&signature, move |this, _, event, cx| {
                    changed(this, event, cx)
                }),
            ],
            id: account.id,
            model,
            name,
            sender_name,
            aliases,
            signature,
            keep_offline: account.keep_offline,
            logo: account.logo.clone(),
            logo_error: None,
            logo_size: account
                .logo
                .as_deref()
                .and_then(|picture| LogoSize::new(picture, account.logo_width, cx)),
            choosing: None,
            error: None,
        }
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let Some(mut account) = model.accounts.iter().find(|one| one.id == self.id).cloned() else {
            return;
        };
        let name = self.name.read(cx).value().trim().to_owned();
        // An account without a name could not be found in the sidebar.
        account.name = match name.is_empty() {
            true => account.address.clone(),
            false => name,
        };
        account.sender_name = self.sender_name.read(cx).value().trim().to_owned();
        account.signature = self.signature.read(cx).value().to_string();
        account.keep_offline = self.keep_offline;
        account.logo = self.logo.clone();
        account.logo_width = self.logo_size.as_ref().and_then(|size| size.chosen);
        self.error = match read_aliases(&self.aliases.read(cx).value()) {
            Ok(aliases) => {
                account.aliases = aliases;
                None
            }
            Err(error) => Some(error),
        };
        model.send(Command::UpdateAccount(account));
        cx.notify();
    }

    fn remove(&mut self, address: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        let (model, id) = (self.model.clone(), self.id);
        let accounts = &model.read(cx).accounts;
        let account = accounts.iter().find(|account| account.id == id);
        let lost = what_is_lost(account.map_or(0, |account| account.only_here));
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let model = model.clone();
            dialog
                .confirm()
                .title(tf("Remove {address}?", &[("address", &address)]))
                .description(lost.clone())
                .ok_text(t("Remove"))
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, _, cx| {
                    model.read(cx).send(Command::RemoveAccount(id));
                    true
                })
        });
    }
}

impl Render for AccountForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let model = self.model.read(cx);
        let account = model.accounts.iter().find(|one| one.id == self.id);
        let address: SharedString = account.map_or_else(SharedString::default, |account| {
            account.address.clone().into()
        });
        let at_apple = Provider::of(&address) == Provider::ICloud;
        let field = |state: &Entity<InputState>, name: &'static str| {
            div()
                .w(look.size(260.0))
                .child(Styled::h(crate::ui::field(state, name, cx), look.size(36.0)).px_3())
        };
        let this = cx.entity().downgrade();
        let kept = KEEP.iter().position(|(_, keep)| *keep == self.keep_offline);
        let keep = picker(
            t("Mail on this computer"),
            KEEP.iter().map(|(name, _)| t(name).into()).collect(),
            kept.unwrap_or(0),
            move |place, cx| {
                // Fails only when the page is gone.
                let _ = this.update(cx, |this, cx| {
                    if let Some((_, keep)) = KEEP.get(place) {
                        this.keep_offline = *keep;
                        this.save(cx);
                    }
                });
            },
        );
        let error = self.error.clone().map(|error| {
            let error = div().pb_2().text_color(look.negative).child(error);
            error.into_any_element()
        });
        let icloud = at_apple.then(|| {
            let open = plain_button("hide-my-email", t("Open iCloud"))
                .on_click(|_, _, cx| cx.open_url(HIDE_MY_EMAIL));
            row(t("Hide My Email"), open, cx).into_any_element()
        });
        let named = |name: &'static str, state| row(name, field(state, name), cx);
        let mut rows = vec![
            named(t("Name"), &self.name).into_any_element(),
            named(t("Your name in mail"), &self.sender_name).into_any_element(),
            named(t("Other addresses"), &self.aliases).into_any_element(),
        ];
        rows.extend(error);
        rows.push(row(t("Mail on this computer"), keep, cx).into_any_element());
        rows.extend(icloud);
        let signature = Textarea::new(&self.signature)
            .context_menu(area_menu(&self.signature))
            .aria_label(t("Signature"))
            .border_color(look.edge())
            .bg(look.fill());
        v_flex()
            .w_full()
            .child(group(rows, cx))
            .child(heading(t("Signature"), cx))
            .child(signature)
            .child(div().pt_3().child(group(self.logo_rows(cx), cx)))
            .child(
                h_flex().pt_8().child(
                    plain_button("remove-account", t("Remove account"))
                        .text_color(look.negative)
                        .rounded(px(999.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.remove(address.clone(), window, cx);
                        })),
                ),
            )
            .child(div().h_4())
            .children((!self.is_signed_in(cx)).then(|| quiet(t("Signed out"), cx)))
    }
}

impl AccountForm {
    fn is_signed_in(&self, cx: &Context<Self>) -> bool {
        let accounts = &self.model.read(cx).accounts;
        let account = accounts.iter().find(|one| one.id == self.id);
        account.is_none_or(|account| !account.state.needs_sign_in())
    }
}

/// What goes with an account. Some mails can be on this computer only.
fn what_is_lost(only_here: u32) -> SharedString {
    let removed = t("Removes its mail and sign-in from this computer.");
    let rest = match only_here {
        0 => t("Your mail stays at your provider.").to_owned(),
        some => tn(
            some as usize,
            "Mail at your provider stays. {n} draft or unsent mail is only here and will be lost.",
            "Mail at your provider stays. {n} drafts or unsent mails are only here and will be lost.",
        ),
    };
    format!("{removed} {rest}").into()
}

#[cfg(test)]
impl AccountForm {
    pub fn type_name(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.name.update(cx, |field, cx| {
            field.focus(window, cx);
            field.set_value(name.to_owned(), window, cx);
        });
        self.save(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mails_that_would_be_lost_are_named() {
        assert!(what_is_lost(0).ends_with("Your mail stays at your provider."));
        assert!(what_is_lost(1).ends_with("will be lost."));
        assert!(what_is_lost(3).contains(" 3 drafts"));
    }

    #[test]
    fn aliases_are_addresses_only() {
        let read = read_aliases("a@x.com, Mia <b@x.com>").unwrap();
        assert_eq!(read, ["a@x.com", "b@x.com"]);
        assert_eq!(read_aliases(" "), Ok(Vec::new()));
        assert!(read_aliases("a@x.com, mia").unwrap_err().contains("mia"));
    }
}
