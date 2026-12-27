//! A new language reaches the screen at once. What kept a text is made again.

use gpui::{Context, Window};

use super::Shell;
use super::pages::Page;
use crate::keys;

impl Shell {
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
