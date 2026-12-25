//! The settings: sections on the left, rows on the right.

mod account_list;
mod accounts;
mod ai;
mod filters;
mod lists;
mod mail_app;
mod newsletters;
mod page;
mod rows;
mod snippets;
#[cfg(test)]
mod tests;
mod update;

use barre_core::protocol::{AccountId, Command};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, AppContext, Context, Entity, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_component::{Sizable, h_flex, v_flex};

pub use lists::{ask_delete_all, ask_passphrase, fingerprint};
pub use page::{change, picker, quiet};

use crate::layout::{GAP, has_names, sidebar_width};
use crate::model::Model;
use crate::motion;
use crate::shell::sheet;
use crate::sidebar::{SPACE, pill, place};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{glide, icon_button};
use accounts::AccountForm;
use ai::AiPane;
use filters::FiltersForm;
use snippets::SnippetsPane;

/// Rows wider than this are hard to follow from title to value.
pub const PAGE_WIDTH: f32 = 640.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Accounts,
    Appearance,
    Mail,
    Snippets,
    Newsletters,
    Filters,
    Notifications,
    Ai,
    Privacy,
    Security,
    Shortcuts,
    About,
}

impl Section {
    pub const ALL: [(Self, &str, IconName); 12] = [
        (Self::Accounts, "Accounts", IconName::User),
        (Self::Appearance, "Appearance", IconName::Palette),
        (Self::Mail, "Mail", IconName::Mail),
        (Self::Snippets, "Snippets", IconName::List),
        (Self::Newsletters, "Newsletters", IconName::Tray),
        (Self::Filters, "Filters", IconName::List),
        (Self::Notifications, "Notifications", IconName::Bell),
        (Self::Ai, "AI", IconName::Drafts),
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
    /// Built when its page is shown for the first time.
    ai: Option<Entity<AiPane>>,
    /// Built like `ai`.
    snippets: Option<Entity<SnippetsPane>>,
    filters: Option<Entity<FiltersForm>>,
    _model: Subscription,
}

impl EventEmitter<SettingsEvent> for SettingsPane {}

impl SettingsPane {
    pub fn new(model: Entity<Model>, section: Section, cx: &mut Context<Self>) -> Self {
        ask_for_lists(&model, section, cx);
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
            ai: None,
            snippets: None,
            filters: None,
        }
    }

    pub fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.account = None;
        ask_for_lists(&self.model, section, cx);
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

    fn sections(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let named = has_names(window, cx);
        let chosen = Section::ALL.iter().position(|one| one.0 == self.section);
        let entries = Section::ALL.map(|(section, name, icon)| {
            let active = section == self.section;
            place(name, icon, name, named, cx)
                .role(Role::Tab)
                .aria_selected(active)
                .when(active, |row| {
                    row.text_color(look.ink).font_weight(FontWeight::MEDIUM)
                })
                .when(!active, |row| row.hover(|row| row.bg(look.hover)))
                .on_click(cx.listener(move |this, _, _, cx| this.show(section, cx)))
        });
        let pill = pill("sections-pill", chosen, window, cx);
        // The way out stands where the eye starts and says where it leads.
        let back = place("close-settings", IconName::Back, "Back to mail", named, cx)
            .h(look.size(40.0))
            .text_color(look.ink)
            .font_weight(FontWeight::MEDIUM)
            .bg(look.fill())
            .hover(|back| back.bg(look.ink.opacity(0.09)))
            .active(|back| back.bg(look.ink.opacity(0.12)))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::Close)));
        v_flex()
            .h_full()
            .flex_none()
            .w(sidebar_width(window, cx))
            .px_3()
            .pt(px(GAP) + look.size(8.0))
            .gap_6()
            .child(back)
            .child(
                v_flex()
                    .id("sections")
                    .role(Role::TabList)
                    .aria_label("Sections")
                    .relative()
                    .gap(px(SPACE))
                    .child(pill)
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
                let mut all = page::lines(rows::MAIL, model, cx);
                all.extend(lists::default_account(model, cx));
                all.push(mail_app::row(model, cx));
                parts.push(page::group(all, cx));
            }
            Section::Snippets => {
                parts.extend(self.snippets.clone().map(IntoElement::into_any_element))
            }
            Section::Filters => {
                parts.extend(self.filters.clone().map(IntoElement::into_any_element));
            }
            Section::Newsletters => parts.push(newsletters::page(model, cx)),
            Section::Notifications => {
                parts.push(page::group(lists::notify_accounts(model, cx), cx));
                parts.push(div().h(px(16.0)).into_any_element());
                parts.push(page::rows(rows::NOTIFICATIONS, model, cx));
            }
            Section::Ai => parts.extend(self.ai.clone().map(IntoElement::into_any_element)),
            Section::Privacy => {
                parts.push(page::rows(rows::PRIVACY, model, cx));
                parts.extend(lists::logos_loading(model, cx));
                parts.push(lists::trusted_senders(model, cx));
                parts.push(lists::blocked_senders(model, cx));
            }
            Section::Security => {
                let mut all = vec![lists::app_lock(model, cx)];
                all.extend(page::lines(rows::SECURITY, model, cx));
                parts.push(page::group(all, cx));
                parts.extend(lists::certificates(model, cx));
                parts.push(lists::delete_everything(model, cx));
            }
            Section::Shortcuts => parts.push(lists::shortcuts(cx)),
            Section::About => {
                let mut all = update::part(model, cx);
                all.push(lists::licenses(cx));
                all.extend(lists::libraries(cx));
                all.extend(lists::log_folder(cx));
                parts.push(page::group(all, cx));
            }
        }
        parts
    }
}

/// They are looked up each time the page is opened.
fn ask_for_lists(model: &Entity<Model>, section: Section, cx: &gpui::App) {
    if section == Section::Newsletters {
        model.read(cx).send(Command::ShowLists);
    }
}

impl Render for SettingsPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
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
        if self.section == Section::Ai && self.ai.is_none() {
            let model = self.model.clone();
            self.ai = Some(cx.new(|cx| AiPane::new(model, window, cx)));
        }
        if self.section == Section::Snippets && self.snippets.is_none() {
            let model = self.model.clone();
            self.snippets = Some(cx.new(|cx| SnippetsPane::new(model, window, cx)));
        }
        if self.section == Section::Filters && self.filters.is_none() {
            let model = self.model.clone();
            self.filters = Some(cx.new(|cx| FiltersForm::new(model, window, cx)));
        }
        let content = self.content(cx);
        // Each page rises once when it is chosen.
        let shown = SharedString::from(format!("settings-{title}"));
        let scroll = window.use_keyed_state(shown.clone(), cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        h_flex()
            .size_full()
            .items_start()
            .text_size(look.text())
            .child(self.sections(window, cx))
            .child(
                div().h_full().flex_1().min_w_0().p(px(GAP)).pl_0().child(
                    sheet(cx)
                        .relative()
                        .child(
                            v_flex()
                                .id("settings-page")
                                .role(Role::TabPanel)
                                .aria_label(title.clone())
                                .size_full()
                                .items_center()
                                .overflow_y_scroll()
                                .track_scroll(&scroll)
                                .child(
                                    v_flex()
                                        .w_full()
                                        .max_w(look.size(PAGE_WIDTH))
                                        .px_6()
                                        .py_10()
                                        .child(
                                            h_flex().gap_2().pb_6().children(back).child(
                                                crate::ui::title(title, look.text_title())
                                                    .min_w_0()
                                                    .truncate(),
                                            ),
                                        )
                                        .child(motion::arrive(
                                            v_flex().w_full().children(content),
                                            shown,
                                        )),
                                ),
                        )
                        .child(glide("settings-glide", &scroll)),
                ),
            )
    }
}
