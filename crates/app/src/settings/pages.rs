//! What each section shows. A page starts with its first group, without a
//! heading, so that all of them begin at the same height.

use barre_i18n::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Window, div};
use gpui_component::v_flex;

use super::{
    Section, SettingsPane, lists, mail_app, newsletters, page, rows, senders, system, update,
};
use crate::theme::ActiveLook;

impl SettingsPane {
    pub(super) fn content(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let model = &self.model.clone();
        let mut parts = Vec::new();
        match self.section {
            Section::Accounts => match &self.account {
                Some(form) => parts.push(form.clone().into_any_element()),
                None => parts = self.accounts(cx),
            },
            Section::General => {
                let mut look = vec![lists::language(model, cx)];
                look.extend(page::lines(rows::APPEARANCE, model, cx));
                parts.push(page::group(look, cx));
                let mut all = lists::notify_accounts(model, cx);
                all.extend(page::lines(rows::NOTIFICATIONS, model, cx));
                all.extend(system::rows(self.blocked, &model.read(cx).settings, cx));
                parts.push(titled(t("Notifications"), page::group(all, cx), cx));
            }
            Section::Mail => {
                let mut all = page::lines(rows::MAIL, model, cx);
                all.extend(lists::default_account(model, cx));
                // Linux and macOS have their own settings for this.
                if cfg!(windows) {
                    all.push(mail_app::row(model, cx));
                }
                parts.push(page::group(all, cx));
                parts.push(titled(t("Senders"), senders::list(model, cx), cx));
                if let Some(filters) = self.filters.clone() {
                    parts.push(titled(t("Filters"), filters, cx));
                }
                if let Some(snippets) = self.snippets.clone() {
                    parts.push(titled(t("Snippets"), snippets, cx));
                }
            }
            Section::Newsletters => parts.push(newsletters::page(model, window, cx)),
            Section::Ai => parts.extend(self.ai.clone().map(IntoElement::into_any_element)),
            Section::Privacy => {
                let mut privacy = page::lines(rows::PRIVACY, model, cx);
                if model.read(cx).statistics {
                    privacy.extend(page::lines(rows::STATISTICS, model, cx));
                }
                parts.push(page::group(privacy, cx));
                parts.extend(lists::logos_loading(model, cx));
                let mut all = vec![lists::app_lock(model, cx)];
                all.extend(page::lines(rows::SECURITY, model, cx));
                parts.push(titled(t("Security"), page::group(all, cx), cx));
                parts.extend(lists::certificates(model, cx));
            }
            Section::About => {
                let mut all = update::part(model, cx);
                all.push(lists::welcome(cx));
                all.push(lists::questions(cx));
                all.push(lists::licenses(cx));
                all.extend(lists::libraries(cx));
                all.extend(lists::log_folder(cx));
                parts.push(page::group(all, cx));
                parts.push(titled(t("Shortcuts"), lists::shortcuts(cx), cx));
                let backup = page::group([self.backup_part(cx)], cx);
                parts.push(titled(t("Transfer"), backup, cx));
                let reset = page::group([lists::reset(model, cx)], cx);
                parts.push(titled(t("Start over"), reset, cx));
            }
        }
        parts
    }
}

/// A further part of a page.
fn titled(name: &'static str, content: impl IntoElement, cx: &gpui::App) -> AnyElement {
    let title = page::heading(name, cx);
    let part = v_flex().w_full().child(title).child(content);
    div()
        .w_full()
        .text_size(cx.look().text())
        .child(part)
        .into_any_element()
}
