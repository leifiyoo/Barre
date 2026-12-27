//! The settings: sections on the left, rows on the right.

mod account_list;
mod accounts;
mod ai;
mod backup;
mod filters;
mod lists;
mod logo;
mod mail_app;
mod newsletters;
mod page;
mod pages;
mod rows;
mod senders;
mod snippets;
mod system;
#[cfg(test)]
mod tests;
mod update;

use barre_core::protocol::{AccountId, Command};
use barre_i18n::{key, t};
use gpui::prelude::FluentBuilder;
use gpui::{
    AppContext, Context, Corners, Entity, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, div, px,
};
use gpui_component::{Sizable, h_flex, v_flex};

pub use lists::{ask_delete_all, fingerprint};
pub use mail_app::choose as choose_mail_app;
pub use page::{change, picker, quiet};

use crate::layout::{GAP, has_names, lights, sheet_round, sidebar_width};
use crate::model::Model;
use crate::motion;
use crate::shell::pages::sheet;
use crate::sidebar::{SPACE, pill, place};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{Fade, drag_area, glide, icon_button};
use accounts::AccountForm;
use ai::AiPane;
use filters::FiltersForm;
use snippets::SnippetsPane;

/// Rows wider than this are hard to follow from title to value.
pub const PAGE_WIDTH: f32 = 640.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Accounts,
    General,
    Mail,
    Newsletters,
    Ai,
    Privacy,
    About,
}

impl Section {
    pub const ALL: [(Self, &str, IconName); 7] = [
        (Self::Accounts, key("Accounts"), IconName::User),
        (Self::General, key("General"), IconName::Palette),
        (Self::Mail, key("Mail"), IconName::Mail),
        (Self::Newsletters, key("Newsletters"), IconName::Tray),
        (Self::Ai, key("AI"), IconName::Drafts),
        (Self::Privacy, key("Privacy"), IconName::Shield),
        (Self::About, key("About"), IconName::Info),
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
    /// The sender that a new filter was asked for.
    pub filter_from: Option<String>,
    /// The dialog and the file, while they run.
    backup: Option<Task<()>>,
    /// What saving or loading the settings file did.
    backup_note: Option<String>,
    /// What the system does not allow, as far as it was asked.
    blocked: system::Blocked,
    looking: Option<Task<()>>,
    _model: Subscription,
}

impl EventEmitter<SettingsEvent> for SettingsPane {}

impl SettingsPane {
    pub fn new(model: Entity<Model>, section: Section, cx: &mut Context<Self>) -> Self {
        ask_for_lists(&model, section, cx);
        let mut pane = Self {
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
            filter_from: None,
            backup: None,
            backup_note: None,
            blocked: system::Blocked::default(),
            looking: None,
        };
        pane.look_again(cx);
        pane
    }

    pub fn section(&self) -> Section {
        self.section
    }

    pub fn show(&mut self, section: Section, cx: &mut Context<Self>) {
        self.section = section;
        self.account = None;
        ask_for_lists(&self.model, section, cx);
        self.look_again(cx);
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
            let icon = match active {
                true => icon.filled(),
                false => icon,
            };
            place(name, icon, t(name), named, cx)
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
        let back = place(
            "close-settings",
            IconName::Back,
            t("Back to mail"),
            named,
            cx,
        )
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
            .pt((px(GAP) + look.size(8.0)).max(lights(window) + px(GAP)))
            .gap_6()
            .relative()
            .child(
                drag_area("settings-top")
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(lights(window)),
            )
            .child(back)
            .child(
                v_flex()
                    .id("sections")
                    .role(Role::TabList)
                    .aria_label(t("Sections"))
                    .relative()
                    .gap(px(SPACE))
                    .child(pill)
                    .children(entries),
            )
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
        let title = account.map_or_else(|| t(name).to_owned(), |account| account.address.clone());
        let back = self.account.is_some().then(|| {
            icon_button("back", IconName::Back, t("All accounts"))
                .small()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.back(cx);
                }))
        });
        if self.section == Section::Ai && self.ai.is_none() {
            let model = self.model.clone();
            self.ai = Some(cx.new(|cx| AiPane::new(model, window, cx)));
        }
        if self.section == Section::Mail && self.snippets.is_none() {
            let model = self.model.clone();
            self.snippets = Some(cx.new(|cx| SnippetsPane::new(model, window, cx)));
        }
        if self.section == Section::Mail && self.filters.is_none() {
            let model = self.model.clone();
            self.filters = Some(cx.new(|cx| FiltersForm::new(model, window, cx)));
        }
        if let Some(filters) = &self.filters
            && let Some(address) = self.filter_from.take()
        {
            filters.update(cx, |form, cx| form.start_for(&address, window, cx));
        }
        let content = self.content(window, cx);
        // Each page rises once when it is chosen.
        let shown = SharedString::from(format!("settings-{title}"));
        let scroll = window.use_keyed_state(shown.clone(), cx, |_, _| ScrollHandle::new());
        let scroll = scroll.read(cx).clone();
        // Their forms scroll the page when they open.
        if let Some(filters) = &self.filters {
            filters.update(cx, |form, _| form.page = scroll.clone());
        }
        if let Some(snippets) = &self.snippets {
            snippets.update(cx, |form, _| form.page = scroll.clone());
        }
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
                        .child(glide("settings-glide", &scroll).fade(
                            Fade::into_color(look.canvas).corners(Corners::all(sheet_round())),
                        )),
                ),
            )
    }
}

#[cfg(test)]
impl SettingsPane {
    pub fn filters_form(&self) -> Option<Entity<FiltersForm>> {
        self.filters.clone()
    }
}
