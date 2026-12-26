//! The version of Barre, and the button that looks for a newer one.

use barre_core::update::Version;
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
    let ours = page::quiet(env!("CARGO_PKG_VERSION"), cx);
    let version = page::row("Version", ours, cx).into_any_element();
    // Without a key or a package there is nothing to look with.
    if !model.read(cx).updates {
        let open = plain_button("open-releases", "Open downloads")
            .on_click(|_, _, cx| cx.open_url(updates::RELEASES));
        let by_hand = page::row("Updates by hand", open, cx);
        return vec![version, by_hand.into_any_element()];
    }
    let update = &model.read(cx).update;
    let title = match update {
        Update::Unchecked | Update::Failed(_) => "Updates".to_owned(),
        Update::Checking => "Checking for updates…".to_owned(),
        Update::Current => "Barre is up to date".to_owned(),
        Update::Downloading(version) => format!("Downloading Barre {version}…"),
        Update::Ready(version) | Update::Installing(version) | Update::NotInstalled(version, _) => {
            format!("Barre {version} is ready")
        }
    };
    let buttons = match update.ready() {
        Some(version) => h_flex()
            .gap_2()
            .children(whats_new(version))
            .child(restart(update)),
        None => h_flex().child(look(update)),
    };
    let mut all = vec![version, page::row(title, buttons, cx).into_any_element()];
    let why = match update {
        Update::Failed(why) => page::quiet(why.clone(), cx),
        Update::NotInstalled(_, why) => page::quiet(why.clone(), cx).text_color(cx.look().negative),
        _ => return all,
    };
    all.push(why.pb_3().into_any_element());
    all
}

fn look(update: &Update) -> Button {
    let busy = matches!(update, Update::Checking | Update::Downloading(_));
    plain_button("check-for-updates", "Check for updates")
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::CheckForUpdates), cx))
}

/// Opens the page of the release in the browser.
fn whats_new(version: Version) -> Option<Button> {
    let page = updates::notes(version)?;
    let button = plain_button("whats-new", "What\'s new");
    Some(button.on_click(move |_, _, cx| cx.open_url(&page)))
}

fn restart(update: &Update) -> Button {
    let busy = matches!(update, Update::Installing(_));
    plain_button("install-update", "Restart to update")
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::InstallUpdate), cx))
}
