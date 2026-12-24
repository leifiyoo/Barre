//! The version of Barre, and a newer one if there is one.

use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled};
use gpui_component::button::Button;
use gpui_component::{Disableable, v_flex};

use super::{page, rows};
use crate::keys;
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::ui::plain_button;
use crate::updates::Update;

pub fn part(model: &Entity<Model>, cx: &App) -> AnyElement {
    let ours = page::quiet(env!("CARGO_PKG_VERSION"), cx);
    let part = v_flex().w_full().child(page::row("Version", ours, cx));
    if !model.read(cx).updates {
        return part.into_any_element();
    }
    let part = part.child(page::rows(rows::ABOUT, model, cx));
    let update = &model.read(cx).update;
    let part = match update.version() {
        None => part,
        Some(version) => {
            let title = format!("Barre {version} is available");
            part.child(page::row(title, install(update), cx))
        }
    };
    let look = cx.look();
    match update {
        Update::Unknown(why) => part.child(page::quiet(why.clone(), cx)),
        Update::NotInstalled(_, why) => {
            part.child(page::quiet(why.clone(), cx).text_color(look.negative))
        }
        _ => part,
    }
    .into_any_element()
}

fn install(update: &Update) -> Button {
    let busy = matches!(update, Update::Installing(_));
    plain_button("install-update", "Install and restart")
        .loading(busy)
        .disabled(busy)
        .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::InstallUpdate), cx))
}
