//! The version of Barre, and a newer one if there is one.

use gpui::{AnyElement, App, Entity, IntoElement, Styled};
use gpui_component::Disableable;
use gpui_component::button::Button;

use super::{page, rows};
use crate::keys;
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::plain_button;
use crate::updates::Update;

pub fn part(model: &Entity<Model>, cx: &App) -> Vec<AnyElement> {
    let ours = page::quiet(env!("CARGO_PKG_VERSION"), cx);
    let mut all = vec![page::row("Version", ours, cx).into_any_element()];
    if !model.read(cx).updates {
        return all;
    }
    all.extend(page::lines(rows::ABOUT, model, cx));
    let update = &model.read(cx).update;
    if let Some(version) = update.version() {
        let title = format!("Barre {version} is available");
        all.push(page::row(title, install(update), cx).into_any_element());
    }
    let why = match update {
        Update::Unknown(why) => page::quiet(why.clone(), cx),
        Update::NotInstalled(_, why) => page::quiet(why.clone(), cx).text_color(cx.look().negative),
        _ => return all,
    };
    all.push(why.pb_3().into_any_element());
    all
}

fn install(update: &Update) -> Button {
    let busy = matches!(update, Update::Installing(_));
    plain_button("install-update", "Install and restart")
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::InstallUpdate), cx))
}
