//! What has to be made again when the screen or the language changes.

use gpui::{Context, Window};

use super::Shell;
use super::pages::Page;
use crate::keys;
use crate::theme::ActiveLook;

impl Shell {
    /// The window came to a screen with another scale.
    pub(super) fn follow_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let glass = cx.look().glass;
        if glass.is_some_and(|scale| scale != window.scale_factor()) {
            self.restyle(window, cx);
        }
    }

    /// A new language reaches the screen at once. What kept a text is made again.
    pub(super) fn follow_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        barre_i18n::choose(&self.model.read(cx).settings.language);
        let now = barre_i18n::current();
        if std::mem::replace(&mut self.spoken, now) == now {
            return;
        }
        keys::menus(cx);
        self.list.update(cx, |list, _| list.make_again());
        if let Page::Settings(page, _) = &self.page {
            let section = page.read(cx).section();
            self.open_settings(section, window, cx);
        }
        cx.refresh_windows();
    }
}
