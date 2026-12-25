//! The parts of settings pages that are not a plain row.

use barre_core::protocol::{Command, PinnedCertificate, Settings};
use gpui::{
    AnyElement, App, AppContext, Entity, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div, px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{Sizable, WindowExt, h_flex, v_flex};

use super::page::{change, group, heading, picker, quiet, row};
use crate::keys::SHORTCUTS;
use crate::lock::PassphraseForm;
use crate::model::Model;
use crate::places;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{gliding, icon_button, plain_button, switch};

/// A SHA-256 the way browsers show it, in two halves for two lines.
pub fn fingerprint(sha256: &[u8; 32]) -> String {
    let pairs: Vec<_> = sha256.iter().map(|byte| format!("{byte:02X}")).collect();
    let halves: Vec<_> = pairs.chunks(16).map(|half| half.join(" ")).collect();
    halves.join("\n")
}

/// Which account writes new mail. Without a second one there is no choice.
pub fn default_account(model: &Entity<Model>, cx: &App) -> Option<AnyElement> {
    let data = model.read(cx);
    if data.accounts.len() < 2 {
        return None;
    }
    let ids: Vec<_> = data.accounts.iter().map(|account| account.id).collect();
    let names = data.accounts.iter().map(|one| one.name.clone().into());
    let chosen = data.settings.default_account;
    let chosen = ids.iter().position(|id| Some(*id) == chosen).unwrap_or(0);
    let model = model.clone();
    let value = picker(
        "Write new mail with",
        names.collect(),
        chosen,
        move |place, cx| {
            change(&model, cx, |settings| {
                settings.default_account = ids.get(place).copied();
            });
        },
    );
    Some(row("Write new mail with", value, cx).into_any_element())
}

pub fn notify_accounts(model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    let accounts = &model.read(cx).accounts;
    let all = accounts.iter().map(|account| {
        let (model, account) = (model.clone(), account.clone());
        let title = account.name.clone();
        let value = switch(title.clone(), account.notify, move |on, _, cx| {
            let mut account = account.clone();
            account.notify = on;
            model.read(cx).send(Command::UpdateAccount(account));
        });
        row(title, value, cx).into_any_element()
    });
    all.collect()
}

/// Addresses that the user can take off a list again.
fn senders(
    title: &'static str,
    list: fn(&mut Settings) -> &mut Vec<String>,
    model: &Entity<Model>,
    cx: &App,
) -> AnyElement {
    let addresses = list(&mut model.read(cx).settings.clone()).clone();
    if addresses.is_empty() {
        let none = row(title, quiet("None", cx), cx);
        return div().pt_4().child(group([none], cx)).into_any_element();
    }
    let all = addresses.into_iter().enumerate().map(|(place, address)| {
        let (model, gone) = (model.clone(), address.clone());
        let remove = icon_button((title, place), IconName::Close, "Remove")
            .small()
            .on_click(move |_, _, cx| {
                change(&model, cx, |settings| {
                    list(settings).retain(|one| *one != gone);
                });
            });
        row(address, remove, cx)
    });
    v_flex()
        .child(heading(title, cx))
        .child(group(all, cx))
        .into_any_element()
}

/// Says that logos are still on their way, as long as they are.
pub fn logos_loading(model: &Entity<Model>, cx: &App) -> Option<AnyElement> {
    let text = match model.read(cx).logos_loading {
        0 => return None,
        1 => "Loading 1 logo…".to_owned(),
        left => format!("Loading {left} logos…"),
    };
    Some(quiet(text, cx).pt_2().px_4().into_any_element())
}

pub fn trusted_senders(model: &Entity<Model>, cx: &App) -> AnyElement {
    senders("Trusted senders", |all| &mut all.trusted_senders, model, cx)
}

pub fn blocked_senders(model: &Entity<Model>, cx: &App) -> AnyElement {
    senders("Blocked senders", |all| &mut all.blocked_senders, model, cx)
}

pub fn certificates(model: &Entity<Model>, cx: &App) -> Option<AnyElement> {
    let pinned = model.read(cx).settings.pinned_certificates.clone();
    if pinned.is_empty() {
        return None;
    }
    let all = pinned.into_iter().enumerate().map(|(place, pin)| {
        let PinnedCertificate { host, port, sha256 } = pin.clone();
        let model = model.clone();
        let remove = icon_button(("remove-pin", place), IconName::Close, "Remove")
            .small()
            .on_click(move |_, window, cx| ask_remove_pin(&model, &pin, window, cx));
        v_flex()
            .pb_3()
            .child(row(
                format!("{host}, port {port}"),
                div().debug_selector(|| "remove-pin".into()).child(remove),
                cx,
            ))
            .child(quiet(fingerprint(&sha256), cx).text_size(cx.look().size(12.0)))
    });
    let list = v_flex()
        .child(heading("Accepted certificates", cx))
        .child(group(all, cx));
    Some(list.into_any_element())
}

fn ask_remove_pin(
    model: &Entity<Model>,
    pin: &PinnedCertificate,
    window: &mut Window,
    cx: &mut App,
) {
    let (model, pin) = (model.clone(), pin.clone());
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let (model, pin) = (model.clone(), pin.clone());
        dialog
            .confirm()
            .title("Remove this certificate?")
            .description(format!(
                "Barre then no longer connects to {}, unless its certificate is trusted by \
                 this computer. To accept one again, remove the account and add it again.",
                pin.host
            ))
            .ok_text("Remove")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                change(&model, cx, |settings| {
                    settings.pinned_certificates.retain(|one| *one != pin);
                });
                true
            })
    });
}

pub fn app_lock(model: &Entity<Model>, cx: &App) -> AnyElement {
    let on = model.read(cx).settings.app_lock;
    let model = model.clone();
    let value = switch("Lock with a passphrase", on, move |on, window, cx| {
        if on {
            ask_passphrase(&model, window, cx);
        } else {
            model.read(cx).send(Command::SetPassphrase(None));
        }
    });
    row("Lock with a passphrase", value, cx).into_any_element()
}

/// Opens the form for a new passphrase.
pub fn ask_passphrase(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| PassphraseForm::new(model.clone(), window, cx));
    window
        .subscribe(
            &form,
            cx,
            |_, _: &crate::lock::PassphraseSet, window, cx| {
                window.close_all_dialogs(cx);
            },
        )
        .detach();
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .title("Set a passphrase")
            .w(cx.look().size(360.0))
            // `Enter` belongs to the fields. The dialog would close on it.
            .on_ok(|_, _, _| false)
            .child(form.clone())
    });
}

/// Alone at the end of the page.
pub fn delete_everything(model: &Entity<Model>, cx: &App) -> AnyElement {
    let model = model.clone();
    let button = plain_button("delete-all", "Delete all data")
        .text_color(cx.look().negative)
        .on_click(move |_, window, cx| {
            let text = "All accounts, mail and settings are deleted from this computer. \
                        Drafts that are not on the server yet are lost.";
            ask_delete_all(&model, text, window, cx);
        });
    h_flex().pt_8().child(button).into_any_element()
}

pub fn ask_delete_all(
    model: &Entity<Model>,
    text: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let model = model.clone();
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let model = model.clone();
        dialog
            .confirm()
            .title("Delete all data?")
            .description(text)
            .ok_text("Delete")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                model.read(cx).send(Command::DeleteAllData);
                true
            })
    });
}

pub fn shortcuts(cx: &App) -> AnyElement {
    let look = cx.look();
    let all = SHORTCUTS.iter().map(|(name, keys)| {
        let keys = keys.split(' ').map(|key| {
            div()
                .min_w(look.size(22.0))
                .px_1p5()
                .py_0p5()
                .rounded(px(6.0))
                .bg(look.fill())
                .text_center()
                .child(key)
        });
        row(*name, h_flex().gap_1().children(keys), cx).min_h(look.size(40.0))
    });
    group(all, cx)
}

/// `None` if there is no log, as in the demo.
pub fn log_folder(cx: &App) -> Option<AnyElement> {
    let folder = places::log().filter(|folder| folder.is_dir())?;
    let open =
        plain_button("log-folder", "Open").on_click(move |_, _, cx| cx.open_with_system(&folder));
    Some(row("Log folder", open, cx).into_any_element())
}

/// `None` if Barre was not installed.
pub fn libraries(cx: &App) -> Option<AnyElement> {
    let file = places::licenses()?;
    let open =
        plain_button("libraries", "Open").on_click(move |_, _, cx| cx.open_with_system(&file));
    Some(row("Licenses of the libraries", open, cx).into_any_element())
}

pub fn licenses(cx: &App) -> AnyElement {
    let show = plain_button("licenses", "Show").on_click(|_, window, cx| {
        window.open_dialog(cx, |dialog, _, cx| {
            let look = cx.look();
            let parts = [
                ("Barre", include_str!("../../../../LICENSE-MIT")),
                (
                    "Inter",
                    include_str!("../../assets/fonts/LICENSE-INTER.txt"),
                ),
                ("Pond", include_str!("../../assets/icons/LICENSE-POND.txt")),
            ];
            let parts = parts.map(|(name, text)| {
                v_flex()
                    .child(heading(name, cx))
                    .child(quiet(text, cx).text_size(look.text_small()))
            });
            dialog.title("Licenses").w(look.size(560.0)).child(gliding(
                "license-glide",
                div()
                    .id("license-text")
                    .max_h(look.size(360.0))
                    .children(parts),
            ))
        });
    });
    row("Licenses", show, cx).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fingerprint_can_be_compared_by_eye() {
        let text = fingerprint(&std::array::from_fn(|i| i as u8));
        assert!(text.starts_with("00 01 02"));
        assert!(text.ends_with("1E 1F"));
        assert_eq!(text.lines().count(), 2);
    }
}
