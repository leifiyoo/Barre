//! What a right click in a text field offers. The menu of Windows that the library
//! opens there looks like no other and keeps the pointer of the text.

use barre_i18n::t;
use std::rc::Rc;

use gpui::{Action, App, Entity, Focusable, Window};
use gpui_component::input::{
    Copy, CorrectSpelling, Cut, InputState, LearnSpelling, Paste, SelectAll, TextareaState,
};
use gpui_component::menu::PopupMenu;
use gpui_component::native_menu::NativeMenu;

use super::menu_item;
use super::pointer::open_at;

/// For `context_menu` of an [`gpui_component::input::Input`].
pub fn field_menu(
    state: &Entity<InputState>,
) -> impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static {
    // Weak, because the field keeps this function. A strong handle would keep the
    // field, and all that is typed into it, until Barre ends.
    let state = state.downgrade();
    move |_, window, cx| {
        if let Some(state) = state.upgrade() {
            let field = state.read(cx);
            let can = field.context_menu_capabilities();
            let wrong = field.context_menu_misspelling(cx);
            let focus = field.focus_handle(cx);
            show(Offer::new(can, wrong), focus, window, cx);
        }
        // Empty, so that Windows shows nothing.
        NativeMenu::new()
    }
}

/// The same for a [`gpui_component::input::Textarea`].
pub fn area_menu(
    state: &Entity<TextareaState>,
) -> impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static {
    let state = state.downgrade();
    move |_, window, cx| {
        if let Some(state) = state.upgrade() {
            let field = state.read(cx);
            let can = field.context_menu_capabilities();
            let wrong = field.context_menu_misspelling(cx);
            let focus = field.focus_handle(cx);
            show(Offer::new(can, wrong), focus, window, cx);
        }
        NativeMenu::new()
    }
}

#[derive(Clone)]
struct Offer {
    copy: bool,
    edit: bool,
    wrong: Option<Vec<gpui::SharedString>>,
}

impl Offer {
    fn new(
        can: gpui_base::input::InputContextMenuCapabilities,
        wrong: Option<gpui_component::input::Misspelling>,
    ) -> Self {
        Self {
            copy: can.is_copyable(),
            edit: !can.is_disabled() && !can.is_readonly(),
            wrong: wrong.map(|wrong| wrong.guesses),
        }
    }

    fn fill(&self, menu: PopupMenu) -> PopupMenu {
        let line = |name: &'static str, on: bool, action: Box<dyn Action>| {
            menu_item(name, None).disabled(!on).action(action)
        };
        let menu = match &self.wrong {
            Some(guesses) => {
                let menu = guesses.iter().fold(menu, |menu, guess| {
                    let replacement = guess.clone();
                    menu.item(
                        menu_item(guess.clone(), None)
                            .action(Box::new(CorrectSpelling { replacement })),
                    )
                });
                menu.item(menu_item(t("Learn spelling"), None).action(Box::new(LearnSpelling)))
                    .separator()
            }
            None => menu,
        };
        menu.item(line(t("Cut"), self.edit && self.copy, Box::new(Cut)))
            .item(line(t("Copy"), self.copy, Box::new(Copy)))
            .item(line(t("Paste"), self.edit, Box::new(Paste)))
            .separator()
            .item(line(t("Select all"), true, Box::new(SelectAll)))
    }
}

fn show(offer: Offer, focus: gpui::FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(&focus, cx);
    let build = move |menu: PopupMenu, _: &mut Window, _: &mut gpui::Context<PopupMenu>| {
        offer.fill(menu.action_context(focus.clone()))
    };
    open_at(window.mouse_position(), Rc::new(build), window, cx);
}
