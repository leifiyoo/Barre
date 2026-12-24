//! The settings: sections on the left, rows on the right.

mod account_list;
mod accounts;
mod lists;
mod mail_app;
mod page;
mod rows;
#[cfg(test)]
mod tests;
mod update;

use barre_core::protocol::AccountId;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, Role, StatefulInteractiveElement, Styled, Subscription,
    Window, div, px,
};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

pub use lists::{ask_delete_all, ask_passphrase, fingerprint};
pub use page::{change, picker, quiet};

use crate::layout::{GAP, Panes, panes};
use crate::model::Model;
use crate::shell::sheet;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button};
use accounts::AccountForm;

/// Rows wider than this are hard to follow from title to value.
const PAGE_WIDTH: f32 = 560.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Accounts,
    Appearance,
    Mail,
    Notifications,
    Privacy,
    Security,
    Shortcuts,
    About,
}

impl Section {
    pub const ALL: [(Self, &str, IconName); 8] = [
        (Self::Accounts, "Accounts", IconName::User),
        (Self::Appearance, "Appearance", IconName::Palette),
        (Self::Mail, "Mail", IconName::Mail),
        (Self::Notifications, "Notifications", IconName::Bell),
        (Self::Privacy, "Privacy", IconName::EyeOff),
        (Self::Security, "Security", IconName::Shield),
        (Self::Shortcuts, "Shortcuts", IconName::Keyboard),
        (Self::About, "About", IconName::Info),
    ];
}

pub enum SettingsEvent {
    AddAccount,
    Close,
}

pub struct SettingsPane {
    model: Entity<Model>,
    section: Section,
    account: Option<Entity<AccountForm>>,
    _model: Subscription,
}

impl EventEmitter<SettingsEvent> for SettingsPane {}

impl SettingsPane {
    pub fn new(model: Entity<Model>, section: Section, cx: &mut Context<Self>) -> Self {
        Self {
            _model: cx.observe(&model, |this, model, cx| {
                // The open account may be gone.
                let gone = this.account.as_ref().is_some_and(|form| {
                    let id = form.read(cx).id;
                    !model.read(cx).accounts.iter().any(|one| one.id == id)
                });
                if gone {
                    this.account = None;
                }
                cx.notify();
            }),
            model,
            section,
            account: None,
        }
    }

    pub fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.account = None;
        cx.notify();
    }

    /// Leaves the page of one account. False if none was open.
    pub fn back(&mut self, cx: &mut Context<Self>) -> bool {
        cx.notify();
        self.account.take().is_some()
    }

    fn open_account(&mut self, id: AccountId, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let found = model.read(cx).accounts.iter().find(|one| one.id == id);
        if let Some(account) = found.cloned() {
            let form = cx.new(|cx| AccountForm::new(model, &account, window, cx));
            self.account = Some(form);
            cx.notify();
        }
    }

    fn sections(&self, narrow: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let entries = Section::ALL.map(|(section, name, icon)| {
            let active = section == self.section;
            by_keyboard(h_flex().id(name), &look)
                .role(Role::Tab)
                .aria_label(name)
                .aria_selected(active)
                .h(look.size(28.0))
                .px_2()
                .gap_2()
                .rounded(px(8.0))
                .when(narrow, |row| row.justify_center())
                .when(active, |row| {
                    row.bg(look.selected).font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |row| row.hover(|row| row.bg(look.hover)))
                .child(Icon::new(icon).size(look.size(16.0)))
                .when(!narrow, |row| row.child(name))
                .on_click(cx.listener(move |this, _, _, cx| this.show(section, cx)))
        });
        v_flex()
            .h_full()
            .flex_none()
            .w(if narrow { px(48.0) } else { look.size(220.0) })
            .p_2()
            .gap_3()
            .child(
                h_flex()
                    .gap_1()
                    .when(narrow, |row| row.justify_center())
                    .child(
                        icon_button("close-settings", IconName::Back, "Back to mail")
                            .small()
                            .on_click(cx.listener(|_, _, _, cx| {
                                cx.emit(SettingsEvent::Close);
                            })),
                    )
                    .when(!narrow, |row| {
                        row.child(div().font_weight(FontWeight::SEMIBOLD).child("Settings"))
                    }),
            )
            .child(
                v_flex()
                    .id("sections")
                    .role(Role::TabList)
                    .aria_label("Sections")
                    .gap_0p5()
                    .children(entries),
            )
    }

    fn content(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let model = &self.model.clone();
        let mut parts = Vec::new();
        match self.section {
            Section::Accounts => match &self.account {
                Some(form) => parts.push(form.clone().into_any_element()),
                None => parts = self.accounts(cx),
            },
            Section::Appearance => parts.push(page::rows(rows::APPEARANCE, model, cx)),
            Section::Mail => {
                parts.push(page::rows(rows::MAIL, model, cx));
                parts.extend(lists::default_account(model, cx));
                parts.push(mail_app::row(model, cx));
            }
            Section::Notifications => {
                parts.extend(lists::notify_accounts(model, cx));
                parts.push(page::rows(rows::NOTIFICATIONS, model, cx));
            }
            Section::Privacy => {
                parts.push(page::rows(rows::PRIVACY, model, cx));
                parts.push(lists::trusted_senders(model, cx));
                parts.push(lists::blocked_senders(model, cx));
            }
            Section::Security => {
                parts.push(lists::app_lock(model, cx));
                parts.push(page::rows(rows::SECURITY, model, cx));
                parts.extend(lists::certificates(model, cx));
                parts.push(lists::delete_everything(model, cx));
            }
            Section::Shortcuts => parts.push(lists::shortcuts(cx)),
            Section::About => {
                parts.push(update::part(model, cx));
                parts.push(lists::licenses(cx));
                parts.extend(lists::libraries(cx));
                parts.extend(lists::log_folder(cx));
            }
        }
        parts
    }
}

impl Render for SettingsPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let narrow = panes(window, cx) == Panes::One;
        let account = self.account.as_ref().and_then(|form| {
            let id = form.read(cx).id;
            let accounts = &self.model.read(cx).accounts;
            accounts.iter().find(|account| account.id == id)
        });
        let names = Section::ALL.iter();
        let name = names
            .clone()
            .find(|(section, ..)| *section == self.section)
            .map_or("", |(_, name, _)| *name);
        let title = account.map_or_else(|| name.to_owned(), |account| account.address.clone());
        let back = self.account.is_some().then(|| {
            icon_button("back", IconName::Back, "All accounts")
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.back(cx);
                }))
        });
        let content = self.content(cx);
        h_flex()
            .size_full()
            .items_start()
            .text_size(look.text())
            .child(self.sections(narrow, cx))
            .child(
                div().h_full().flex_1().min_w_0().p(px(GAP)).pl_0().child(
                    sheet(cx).child(
                        v_flex()
                            .id("settings-page")
                            .role(Role::TabPanel)
                            .aria_label(title.clone())
                            .size_full()
                            .items_center()
                            .overflow_y_scroll()
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(look.size(PAGE_WIDTH))
                                    .px_6()
                                    .py_8()
                                    .child(
                                        h_flex().gap_2().pb_3().children(back).child(
                                            div()
                                                .min_w_0()
                                                .truncate()
                                                .text_size(look.text_title())
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(title),
                                        ),
                                    )
                                    .children(content),
                            ),
                    ),
                ),
            )
    }
}
