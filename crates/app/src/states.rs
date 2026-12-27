//! What is wrong with an account or a message, and what to do about it.

use barre_core::protocol::{Account, AccountState, Command, Service, View};
use barre_i18n::{t, tf, tn, translate};
use gpui::{
    AnyElement, App, Div, Entity, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{Icon, WindowExt, h_flex, v_flex};

use crate::keys::SignInAgain;
use crate::list::one_line;
use crate::model::Model;
use crate::settings::fingerprint;
use crate::theme::{ActiveLook, IconName};
use crate::ui::plain_button;

/// The sentence for the banner. `None` if all is well.
fn trouble(account: &Account) -> Option<String> {
    let name = one_line(&account.name);
    match &account.state {
        AccountState::Ready | AccountState::FirstSync => None,
        AccountState::SignInExpired => {
            Some(tf("{name} needs you to sign in again.", &[("name", &name)]))
        }
        AccountState::NotOffered => Some(tf(
            "{name} gets no mail. This version of Barre cannot sign in there with the browser.",
            &[("name", &name)],
        )),
        AccountState::MailboxFull(reason) => Some(tf(
            "{name} is full. {reason}",
            &[("name", &name), ("reason", &translate(&one_line(reason)))],
        )),
        AccountState::CertificateChanged { .. } => Some(tf(
            "{name} is paused. Its server shows another certificate.",
            &[("name", &name)],
        )),
    }
}

/// A notice with an icon and room for a button.
pub fn notice(text: impl Into<SharedString>, cx: &App) -> gpui::Stateful<Div> {
    let look = cx.look();
    let text = text.into();
    h_flex()
        .id(text.clone())
        .role(Role::Alert)
        .aria_label(text.clone())
        .w_full()
        .min_h(look.size(40.0))
        .flex_wrap()
        .pl_3()
        .pr_1p5()
        .py_1p5()
        .gap_2()
        .rounded(px(8.0))
        .bg(look.hover)
        .text_size(look.text())
        .child(
            Icon::new(IconName::Warning)
                .size(look.size(16.0))
                .flex_none()
                .text_color(look.negative),
        )
        .child(div().flex_1().min_w(look.size(140.0)).child(text))
}

/// Banners above the list, for the accounts whose mail is in it.
pub fn banners(model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    let data = model.read(cx);
    let shown = data.shown_account();
    let accounts = data
        .accounts
        .iter()
        .filter(|account| shown.is_none_or(|id| id == account.id));
    let mut all = Vec::new();
    for account in accounts {
        let Some(text) = trouble(account) else {
            continue;
        };
        let button = match &account.state {
            AccountState::SignInExpired | AccountState::NotOffered => {
                let id = account.id;
                // Microsoft takes no passwords, so the way on is a client of one's own.
                let label = match account.state {
                    AccountState::NotOffered if account.service == Some(Service::Microsoft) => {
                        t("Set up sign-in")
                    }
                    AccountState::NotOffered => t("Use a password"),
                    _ => t("Sign in again"),
                };
                Some(
                    plain_button("sign-in-again", label).on_click(move |_, window, cx| {
                        window.dispatch_action(Box::new(SignInAgain { account: id.0 }), cx);
                    }),
                )
            }
            AccountState::CertificateChanged { host, old, new, .. } => {
                let (model, account) = (model.clone(), account.clone());
                let (host, old, new) = (host.clone(), *old, *new);
                Some(
                    plain_button("compare", t("Compare")).on_click(move |_, window, cx| {
                        compare(&model, &account, &host, [old, new], window, cx);
                    }),
                )
            }
            _ => None,
        };
        all.push(notice(text, cx).children(button).into_any_element());
    }
    if !data.failures.is_empty() && data.view != View::Outbox {
        let model = model.clone();
        let button = plain_button("show-outbox", t("Show")).on_click(move |_, _, cx| {
            model.update(cx, |model, cx| {
                model.show(View::Outbox);
                cx.notify();
            });
        });
        let text = match data.failures.len() {
            1 => t("A message was not sent.").to_owned(),
            count => tn(
                count,
                "{n} message was not sent.",
                "{n} messages were not sent.",
            ),
        };
        all.push(notice(text, cx).child(button).into_any_element());
    }
    all
}

/// Shows both fingerprints. Cancel is the safe choice and has the focus.
fn compare(
    model: &Entity<Model>,
    account: &Account,
    host: &str,
    [old, new]: [[u8; 32]; 2],
    window: &mut Window,
    cx: &mut App,
) {
    let (model, id) = (model.clone(), account.id);
    let title = tf(
        "New certificate for {name}",
        &[("name", &one_line(&account.name))],
    );
    let text = tf(
        "{host} shows another certificate. Someone may be between you and the server. Trust it only if the provider confirms the new one.",
        &[("host", &one_line(host))],
    );
    window.open_alert_dialog(cx, move |dialog, _, cx| {
        let look = cx.look();
        let part = |title: &'static str, sha256: &[u8; 32]| {
            v_flex().gap_1().child(title).child(
                div()
                    .text_size(look.text_small())
                    .text_color(look.ink_secondary)
                    .child(fingerprint(sha256)),
            )
        };
        let model = model.clone();
        dialog
            .confirm()
            .title(title.clone())
            .description(
                v_flex()
                    .gap_3()
                    .text_size(look.text())
                    .child(text.clone())
                    .child(part(t("Until now"), &old))
                    .child(part(t("Now"), &new)),
            )
            .ok_text(t("Trust the new one"))
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                model.read(cx).send(Command::TrustCertificate(id, new));
                true
            })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;
    use gpui::{TestAppContext, px, size};

    #[gpui::test]
    fn every_trouble_says_whose_it_is(cx: &mut TestAppContext) {
        let states = [
            (DemoState::SignInExpired, "sign in again"),
            (DemoState::NotOffered, "gets no mail"),
            (DemoState::MailboxFull, "5 GB"),
            (DemoState::CertificateChanged, "certificate"),
        ];
        for (state, part) in states {
            let (shell, cx) = open(state, cx);
            shell.read_with(cx, |shell, cx| {
                let model = shell.model().read(cx);
                let text = trouble(&model.accounts[0]).unwrap();
                assert!(text.starts_with("iCloud") && text.contains(part), "{text}");
                assert_eq!(trouble(&model.accounts[1]), None);
            });
        }
    }

    #[gpui::test]
    fn an_expired_sign_in_is_renewed_and_the_banner_goes(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::SignInExpired, cx);
        cx.simulate_resize(size(px(480.0), px(480.0)));
        let id = shell.read_with(cx, |shell, cx| shell.model().read(cx).accounts[0].id);
        cx.dispatch_action(SignInAgain { account: id.0 });
        cx.run_until_parked();
        assert!(shell.read_with(cx, |shell, _| shell.setup().is_some()));
        cx.simulate_input("secret");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        shell.read_with(cx, |shell, cx| {
            assert!(shell.setup().is_none());
            assert_eq!(
                shell.model().read(cx).accounts[0].state,
                AccountState::Ready
            );
        });
    }

    #[gpui::test]
    fn a_failed_message_is_sent_again_from_the_outbox(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::SendFailed, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        model.update(cx, |model, cx| {
            model.show(View::Outbox);
            cx.notify();
        });
        cx.run_until_parked();
        let id = model.read_with(cx, |model, _| model.rows[0].id);
        model.update(cx, |model, cx| {
            assert!(model.failures[&id].contains("nils@example.com"));
            model.retry(id);
            cx.notify();
        });
        cx.run_until_parked();
        model.read_with(cx, |model, _| {
            assert!(model.failures.is_empty() && model.rows.is_empty());
        });
    }
}
