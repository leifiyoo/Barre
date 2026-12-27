//! The list of languages, where the first start and the settings offer it.

use barre_core::protocol::Command;
use barre_i18n::{Language, t};
use gpui::{Anchor, AnyElement, App, Entity, IntoElement, SharedString};
use gpui_component::button::Button;

use super::dropdown::{dropdown, menu_item};
use crate::model::Model;
use crate::theme::ActiveLook;

/// As high as the menu may be, so that it fits a small window.
const HIGH: f32 = 340.0;

/// What the button says: the chosen language by its own name.
pub fn language_name(picked: &str) -> SharedString {
    match Language::of_locale(picked) {
        Some(language) => language.name().into(),
        None => t("System language").into(),
    }
}

/// The name of what is being read right now, for the first start, where
/// "system language" would say nothing to somebody who cannot read it.
pub fn spoken_name() -> SharedString {
    barre_i18n::current().name().into()
}

/// "System" and then every language by its own name.
pub fn language_picker(button: Button, side: Anchor, model: Entity<Model>) -> AnyElement {
    dropdown("language", button, side, move |menu, _, cx| {
        let chosen = model.read(cx).settings.language.clone();
        let high = cx.look().size(HIGH);
        let menu = menu.scrollable(true).max_h(high);
        let system = [(SharedString::from(t("System language")), String::new())];
        let named = Language::ALL.map(|one| (one.name().into(), one.code().to_owned()));
        system
            .into_iter()
            .chain(named)
            .fold(menu, |menu, (name, code)| {
                let model = model.clone();
                let checked = code == chosen;
                menu.item(
                    menu_item(name, None)
                        .checked(checked)
                        .on_click(move |_, _, cx: &mut App| pick(&model, &code, cx)),
                )
            })
    })
    .into_any_element()
}

fn pick(model: &Entity<Model>, code: &str, cx: &mut App) {
    model.update(cx, |model, cx| {
        model.settings.language = code.to_owned();
        model.send(Command::SetSettings(Box::new(model.settings.clone())));
        cx.notify();
    });
    barre_i18n::choose(code);
    cx.refresh_windows();
}
