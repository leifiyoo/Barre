//! The version of Barre, and the button that looks for a newer one.

use barre_core::update::{Tag, Version};
use barre_i18n::{t, tf, translate};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled};
use gpui_component::Disableable;
use gpui_component::button::Button;
use gpui_component::h_flex;

use super::page;
use crate::keys;
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::plain_button;
use crate::updates::{self, Update};

pub fn part(model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    // All betas have one version, so the release says more.
    let release = option_env!("BARRE_RELEASE").and_then(Tag::parse);
    let ours = release.map_or_else(
        || env!("CARGO_PKG_VERSION").to_owned(),
        |tag| tag.to_string(),
    );
    let ours = page::quiet(ours, cx);
    let version = page::row(t("Version"), ours, cx).into_any_element();
    let update = &model.read(cx).update;
    let title = match update {
        Update::Unchecked | Update::Failed(_) => t("Updates").to_owned(),
        Update::Checking => t("Checking for updates…").to_owned(),
        Update::Current => t("Barre is up to date").to_owned(),
        Update::Out(tag) => tf("Barre {version} is out", &[("version", &tag.to_string())]),
        Update::Downloading(version) => tf(
            "Downloading Barre {version}…",
            &[("version", &version.to_string())],
        ),
        Update::Ready(version) | Update::Installing(version) | Update::NotInstalled(version, _) => {
            tf(
                "Barre {version} is ready",
                &[("version", &version.to_string())],
            )
        }
    };
    let buttons = match update.ready() {
        None if let Update::Out(tag) = update => h_flex().child(download(tag.page())),
        Some(version) => h_flex()
            .gap_2()
            .children(whats_new(version))
            .child(restart(update)),
        None => h_flex().child(look(update)),
    };
    let mut all = vec![version, page::row(title, buttons, cx).into_any_element()];
    let why = match update {
        Update::Failed(why) => page::quiet(translate(why).into_owned(), cx),
        Update::NotInstalled(_, why) => {
            page::quiet(translate(why).into_owned(), cx).text_color(cx.look().negative)
        }
        _ => return all,
    };
    all.push(why.pb_3().into_any_element());
    all
}

fn look(update: &Update) -> Button {
    let busy = matches!(update, Update::Checking | Update::Downloading(_));
    plain_button("check-for-updates", t("Check for updates"))
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::CheckForUpdates), cx))
}

fn download(page: String) -> Button {
    let button = plain_button("download-update", t("Download"));
    button.on_click(move |_, _, cx| cx.open_url(&page))
}

/// Opens the page of the release in the browser.
fn whats_new(version: Version) -> Option<Button> {
    let page = updates::notes(version)?;
    let button = plain_button("whats-new", t("What\'s new"));
    Some(button.on_click(move |_, _, cx| cx.open_url(&page)))
}

fn restart(update: &Update) -> Button {
    let busy = matches!(update, Update::Installing(_));
    plain_button("install-update", t("Restart to update"))
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::InstallUpdate), cx))
}
