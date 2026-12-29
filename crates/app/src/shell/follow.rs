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
        let night = self.on_night(cx);
        let changed = std::mem::replace(&mut self.night, night) != night;
        if changed || glass.is_some_and(|scale| scale != window.scale_factor()) {
            self.restyle(window, cx);
        }
    }

    /// Adding an account and setting up lie on the night, where only the dark
    /// look can be read.
    pub(super) fn on_night(&self, cx: &Context<Self>) -> bool {
        self.lock.is_none()
            && match &self.page {
                Page::Setup(..) => true,
                Page::Mail => self.tour_is_up(cx),
                _ => false,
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
