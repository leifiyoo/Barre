//! The parts of settings pages that are not a plain row.

use barre_core::protocol::{Command, PinnedCertificate};
use barre_i18n::{key, t, tf, tn};
use gpui::{
    AnyElement, App, Entity, InteractiveElement, IntoElement, ParentElement, Styled, Window, div,
    px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{Sizable, WindowExt, h_flex, v_flex};

use super::page::{change, group, heading, picker, quiet, row, row_with_note};
use crate::keys::{self, SHORTCUTS};
use crate::lock::{ask_passphrase, ask_to_remove};
use crate::model::Model;
use crate::places;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{gliding, icon_button, language_name, language_picker, plain_button, switch};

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
        t("Default account"),
        names.collect(),
        chosen,
        move |place, cx| {
            change(&model, cx, |settings| {
                settings.default_account = ids.get(place).copied();
            });
        },
    );
    Some(row(t("Default account"), value, cx).into_any_element())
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

/// Says that logos are still on their way, as long as they are.
pub fn logos_loading(model: &Entity<Model>, cx: &App) -> Option<AnyElement> {
    let text = match model.read(cx).logos_loading {
        0 => return None,
        1 => t("Loading 1 logo…").to_owned(),
        left => tn(left, "Loading {n} logo…", "Loading {n} logos…"),
    };
    Some(quiet(text, cx).pt_2().px_4().into_any_element())
}

pub fn certificates(model: &Entity<Model>, cx: &App) -> Option<AnyElement> {
    let pinned = model.read(cx).settings.pinned_certificates.clone();
    if pinned.is_empty() {
        return None;
    }
    let all = pinned.into_iter().enumerate().map(|(place, pin)| {
        let PinnedCertificate { host, port, sha256 } = pin.clone();
        let model = model.clone();
        let remove = icon_button(("remove-pin", place), IconName::Close, t("Remove"))
            .small()
            .on_click(move |_, window, cx| ask_remove_pin(&model, &pin, window, cx));
        v_flex()
            .pb_3()
            .child(row(
                tf(
                    "{host}, port {port}",
                    &[("host", &host.to_string()), ("port", &port.to_string())],
                ),
                div().debug_selector(|| "remove-pin".into()).child(remove),
                cx,
            ))
            .child(quiet(fingerprint(&sha256), cx).text_size(cx.look().size(12.0)))
    });
    let list = v_flex()
        .child(heading(t("Accepted certificates"), cx))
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
            .title(t("Remove this certificate?"))
            .description(tf(
                "Barre then no longer connects to {host}, unless its certificate is trusted by \
                 this computer. To accept one again, remove the account and add it again.",
                &[("host", &pin.host)],
            ))
            .ok_text(t("Remove"))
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
    let value = switch(t("Lock with a passphrase"), on, move |on, window, cx| {
        if on {
            ask_passphrase(&model, window, cx);
        } else {
            ask_to_remove(&model, window, cx);
        }
    });
    row(t("Lock with a passphrase"), value, cx).into_any_element()
}

/// At the end of "About", away from what is changed often.
pub fn reset(model: &Entity<Model>, cx: &App) -> AnyElement {
    let model = model.clone();
    let button = plain_button("delete-all", t("Reset…")).on_click(move |_, window, cx| {
        let text = t(
            "Removes your accounts, settings and saved mail from this computer. Your mail \
                      stays at your provider. Unsent mail and drafts saved only here are lost.",
        );
        ask_delete_all(&model, text, window, cx);
    });
    let note = t("Starts over on this computer. Mail at your provider stays.");
    row_with_note(t("Reset Barre"), note, button, cx).into_any_element()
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
            .title(t("Reset Barre?"))
            .description(text)
            .ok_text(t("Reset"))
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
        let keys = t(keys).split(' ').map(|key| {
            let key = crate::keys::named(key);
            div()
                .min_w(look.size(22.0))
                .px_1p5()
                .py_0p5()
                .rounded(px(6.0))
                .bg(look.fill())
                .text_center()
                .child(key)
        });
        row(t(name), h_flex().gap_1().children(keys), cx).min_h(look.size(40.0))
    });
    group(all, cx)
}

pub fn language(model: &Entity<Model>, cx: &App) -> AnyElement {
    let name = language_name(&model.read(cx).settings.language);
    let button = plain_button("language-pick", name.clone())
        .dropdown_caret(true)
        .accessibility_label(format!("{}: {name}", t("Language")));
    let value = language_picker(button, gpui::Anchor::TopRight, model.clone());
    row(t("Language"), value, cx).into_any_element()
}

pub fn welcome(cx: &App) -> AnyElement {
    let show = plain_button("show-welcome", t("Play"))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::ShowWelcome), cx));
    row(t("Opening animation"), show, cx).into_any_element()
}

pub fn questions(cx: &App) -> AnyElement {
    let start = plain_button("set-up-again", t("Start"))
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::SetUp), cx));
    row(t("Set up again"), start, cx).into_any_element()
}

/// `None` if there is no log, as in the demo.
pub fn log_folder(cx: &App) -> Option<AnyElement> {
    let folder = places::log().filter(|folder| folder.is_dir())?;
    let open = plain_button("log-folder", t("Open"))
        .on_click(move |_, _, cx| cx.open_with_system(&folder));
    Some(row(t("Log folder"), open, cx).into_any_element())
}

/// `None` if Barre was not installed.
pub fn libraries(cx: &App) -> Option<AnyElement> {
    let file = places::licenses()?;
    let open =
        plain_button("libraries", t("Open")).on_click(move |_, _, cx| cx.open_with_system(&file));
    Some(row(t("Libraries"), open, cx).into_any_element())
}

/// The list of websites asks for its name to be given.
const DATA_NOTICE: &str = key(
    "Company logos: Simple Icons (CC0). The names and logos are \
    trademarks of their owners.\n\nWell-known websites: Majestic Million by Majestic, \
    https://majestic.com/reports/majestic-million, under CC BY 3.0 \
    (https://creativecommons.org/licenses/by/3.0/), shortened and sorted by name.",
);

pub fn licenses(cx: &App) -> AnyElement {
    let show = plain_button("licenses", t("Show")).on_click(|_, window, cx| {
        window.open_dialog(cx, |dialog, _, cx| {
            let look = cx.look();
            let parts = [
                ("Barre", include_str!("../../../../LICENSE-MIT")),
                (
                    "Inter",
                    include_str!("../../assets/fonts/LICENSE-INTER.txt"),
                ),
                (
                    "Funnel Display",
                    include_str!("../../assets/fonts/LICENSE-FUNNEL.txt"),
                ),
                (
                    "Special Gothic",
                    include_str!("../../assets/fonts/LICENSE-SPECIAL-GOTHIC.txt"),
                ),
                ("Pond", include_str!("../../assets/icons/LICENSE-POND.txt")),
                (
                    "Glass: Glass-HQ",
                    include_str!("../../../glass/LICENSE-GLASS-HQ"),
                ),
                ("Glass: IPR", include_str!("../../../glass/LICENSE-IPR")),
                (t("Logos and websites"), t(DATA_NOTICE)),
            ];
            let parts = parts.map(|(name, text)| {
                v_flex()
                    .child(heading(name, cx))
                    .child(quiet(text, cx).text_size(look.text_small()))
            });
            dialog
                .title(t("Licenses"))
                .w(look.size(560.0))
                .child(gliding(
                    "license-glide",
                    div()
                        .id("license-text")
                        .max_h(look.size(360.0))
                        .children(parts),
                ))
        });
    });
    row(t("Licenses"), show, cx).into_any_element()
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
