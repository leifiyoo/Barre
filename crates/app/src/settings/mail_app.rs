//! Lets the user make Barre the app for mail links.

use barre_i18n::t;
use barre_platform::mail_app::register;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement};

use super::page;
use crate::model::Model;
use crate::ui::plain_button;

/// The page of Windows where the user chooses. No app may choose for them.
const CHOICES: &str = "ms-settings:defaultapps?registeredAppUser=Barre";

/// Tells Windows that Barre can, and opens its page for the choice.
pub fn choose(model: &Entity<Model>, cx: &mut App) {
    let real = model.read(cx).real;
    let model = model.downgrade();
    let done = cx.background_spawn(async move {
        // The demo must not leave anything behind.
        let program = std::env::current_exe()?;
        if real {
            register(&program, "--open")
        } else {
            Ok(())
        }
    });
    cx.spawn(async move |cx| {
        let done = done.await;
        // Fails only when the window is gone.
        let _ = model.update(cx, |model, cx| {
            match done {
                Ok(()) => cx.open_url(CHOICES),
                Err(_) => {
                    model.error = Some(t("Windows did not take Barre as a mail app.").into());
                }
            }
            cx.notify();
        });
    })
    .detach();
}

pub fn row(model: &Entity<Model>, cx: &App) -> AnyElement {
    let model = model.clone();
    let button = plain_button("mail-app", t("Choose in Windows"))
        .on_click(move |_, _, cx| choose(&model, cx));
    page::row(t("App for mail links and .eml files"), button, cx).into_any_element()
}
