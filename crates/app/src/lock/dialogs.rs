//! The dialogs that turn the app lock on and off.

use barre_i18n::t;
use gpui::{App, AppContext, Entity, EventEmitter, ParentElement, Render, Window};
use gpui_component::WindowExt;

use super::passphrase::{PassphraseForm, PassphraseSet};
use super::remove::{PassphraseRemoved, RemoveForm};
use crate::model::Model;
use crate::theme::ActiveLook;

/// Opens the form for a new passphrase.
pub fn ask_passphrase(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| PassphraseForm::new(model.clone(), window, cx));
    open::<_, PassphraseSet>(t("Set a passphrase"), form, window, cx);
}

/// Opens the form that asks for the passphrase and then turns the lock off.
pub fn ask_to_remove(model: &Entity<Model>, window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| RemoveForm::new(model.clone(), window, cx));
    open::<_, PassphraseRemoved>(t("Turn off the lock"), form, window, cx);
}

/// Closes again when the form says it is done.
fn open<F: Render + EventEmitter<Done>, Done: 'static>(
    title: &'static str,
    form: Entity<F>,
    window: &mut Window,
    cx: &mut App,
) {
    window
        .subscribe(&form, cx, |_, _: &Done, window, cx| {
            window.close_all_dialogs(cx);
        })
        .detach();
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .title(title)
            .w(cx.look().size(360.0))
            // `Enter` belongs to the fields. The dialog would close on it.
            .on_ok(|_, _, _| false)
            .child(form.clone())
    });
}
