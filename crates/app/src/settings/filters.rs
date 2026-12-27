//! What happens to new mail on its own.

use barre_i18n::{key, t};
use std::time::Instant;

use barre_core::protocol::{Destination, Filter, Role};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement,
    ParentElement, Render, ScrollHandle, SharedString, Styled, Subscription, Window, div,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{Disableable, Sizable, h_flex, v_flex};

use super::page::{change, group, picker, quiet, reveal, row};
use crate::list::{now, one_line};
use crate::model::Model;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{field, icon_button, plain_button, quiet_button, switch};

const FROM: &str = key("Sender");
const TO: &str = key("Recipient");
const SUBJECT: &str = key("Subject");
/// Each field says what to type by example.
const EXAMPLES: [&str; 3] = [
    "shop@example.com",
    "team@example.com",
    key("Words such as invoice"),
];

/// The list of filters, and the fields for one more.
pub struct FiltersForm {
    model: Entity<Model>,
    from: Entity<InputState>,
    to: Entity<InputState>,
    subject: Entity<InputState>,
    move_to: Destination,
    mark_read: bool,
    flag: bool,
    /// The fields show only while a filter is being made.
    open: bool,
    /// When they were opened, to scroll them into view.
    opened: Option<Instant>,
    /// The scrolling of the settings page.
    pub page: ScrollHandle,
    _model: Subscription,
    _typing: [Subscription; 3],
}

/// Where mail can go, with the names that the user knows.
fn destinations(model: &Model) -> Vec<(Destination, String)> {
    let mut all = vec![
        (Destination::Stay, t("Inbox").to_owned()),
        (Destination::Archive, t("Archive").to_owned()),
        (Destination::Trash, t("Trash").to_owned()),
    ];
    let several = model.accounts.len() > 1;
    for account in &model.accounts {
        for folder in model.folders.get(&account.id).into_iter().flatten() {
            // Those with a role are above, or make no sense.
            if folder.role.is_some_and(|role| role != Role::Flagged) {
                continue;
            }
            let name = match several {
                true => format!("{}, {}", folder.name, account.name),
                false => folder.name.clone(),
            };
            all.push((Destination::Folder(folder.id), one_line(&name)));
        }
    }
    all
}

/// One line about what a filter does.
fn describe(filter: &Filter, destinations: &[(Destination, String)]) -> String {
    let looks = [
        (t("From"), &filter.from),
        (t("To"), &filter.to),
        (t("Subject"), &filter.subject),
    ];
    let looks: Vec<_> = looks
        .iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| format!("{name} \u{201c}{}\u{201d}", one_line(text)))
        .collect();
    let mut does = Vec::new();
    if filter.move_to != Destination::Stay {
        let found = destinations.iter().find(|one| one.0 == filter.move_to);
        does.push(found.map_or(t("Folder that is gone"), |one| one.1.as_str()));
    }
    if filter.mark_read {
        does.push(t("Mark as read"));
    }
    if filter.flag {
        does.push(t("Pin"));
    }
    format!("{} \u{2192} {}", looks.join(", "), does.join(", "))
}

impl FiltersForm {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut input =
            |name: &'static str| cx.new(|cx| InputState::new(window, cx).placeholder(t(name)));
        let [from, to, subject] = EXAMPLES.map(&mut input);
        let mut typing = |state: &Entity<InputState>| {
            cx.subscribe(state, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
        };
        Self {
            _typing: [typing(&from), typing(&to), typing(&subject)],
            _model: cx.observe(&model, |_, _, cx| cx.notify()),
            model,
            from,
            to,
            subject,
            move_to: Destination::default(),
            mark_read: false,
            flag: false,
            open: false,
            opened: None,
            page: ScrollHandle::new(),
        }
    }

    /// What the fields say now.
    fn filter(&self, cx: &App) -> Filter {
        let text = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
        Filter {
            from: text(&self.from),
            to: text(&self.to),
            subject: text(&self.subject),
            move_to: self.move_to,
            mark_read: self.mark_read,
            flag: self.flag,
            since: now(),
        }
    }

    /// It has to look for something and do something.
    fn complete(filter: &Filter) -> bool {
        let does = filter.move_to != Destination::Stay || filter.mark_read || filter.flag;
        filter.looks_for_something() && does
    }

    /// The first field has the focus, so that typing can start at once.
    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        self.opened = Some(Instant::now());
        self.from.update(cx, |field, cx| field.focus(window, cx));
        cx.notify();
    }

    /// The form with the sender filled in.
    pub fn start_for(&mut self, address: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.from.update(cx, |field, cx| {
            field.set_value(address.to_owned(), window, cx);
        });
        self.start(window, cx);
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let filter = self.filter(cx);
        if !Self::complete(&filter) {
            return;
        }
        change(&self.model, cx, |settings| settings.filters.push(filter));
        for field in [&self.from, &self.to, &self.subject] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
        (self.move_to, self.mark_read, self.flag) = (Destination::Stay, false, false);
        self.open = false;
        cx.notify();
    }

    fn list(&self, cx: &App) -> Option<AnyElement> {
        let data = self.model.read(cx);
        let destinations = destinations(data);
        let filters = data.settings.filters.iter().enumerate();
        let rows: Vec<_> = filters
            .map(|(place, filter)| {
                let (model, gone) = (self.model.clone(), filter.clone());
                let remove = icon_button(("remove-filter", place), IconName::Close, t("Remove"))
                    .small()
                    .on_click(move |_, _, cx| {
                        change(&model, cx, |settings| {
                            settings.filters.retain(|one| *one != gone);
                        });
                    });
                let remove = div()
                    .debug_selector(|| "remove-filter".into())
                    .child(remove);
                row(describe(filter, &destinations), remove, cx)
            })
            .collect();
        (!rows.is_empty()).then(|| group(rows, cx))
    }

    fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let destinations = destinations(self.model.read(cx));
        let chosen = destinations.iter().position(|one| one.0 == self.move_to);
        let names = destinations
            .iter()
            .map(|one| SharedString::from(one.1.clone()));
        let this = cx.entity().downgrade();
        let choose = picker(
            t("Move to"),
            names.collect(),
            chosen.unwrap_or(0),
            move |place, cx| {
                let found = destinations.get(place).map(|one| one.0);
                // Fails only when the page is gone.
                let _ = this.update(cx, |this, cx| {
                    this.move_to = found.unwrap_or_default();
                    cx.notify();
                });
            },
        );
        let this = cx.entity().downgrade();
        let read = switch(t("Mark as read"), self.mark_read, move |on, _, cx| {
            // Fails only when the page is gone.
            let _ = this.update(cx, |this, cx| {
                this.mark_read = on;
                cx.notify();
            });
        });
        let this = cx.entity().downgrade();
        let flag = switch(t("Pin"), self.flag, move |on, _, cx| {
            // Fails only when the page is gone.
            let _ = this.update(cx, |this, cx| {
                this.flag = on;
                cx.notify();
            });
        });
        let named = |name: &'static str, state: &Entity<InputState>, cx: &App| {
            v_flex()
                .gap_1()
                .child(quiet(name, cx))
                .child(field(state, name, cx))
        };
        let fields = v_flex()
            .py_3()
            .gap_2()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t("If a new mail has")),
            )
            .child(named(t(FROM), &self.from, cx))
            .child(named(t(TO), &self.to, cx))
            .child(named(t(SUBJECT), &self.subject, cx))
            .child(
                div()
                    .pt_2()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t("Then")),
            );
        let complete = Self::complete(&self.filter(cx));
        let cancel =
            quiet_button("cancel-filter", t("Cancel")).on_click(cx.listener(|this, _, _, cx| {
                this.open = false;
                cx.notify();
            }));
        let add = plain_button("add-filter", t("Add"))
            .debug_selector(|| "add-filter".into())
            .disabled(!complete)
            .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)));
        let all = [
            fields.into_any_element(),
            row(t("Move to"), choose, cx).into_any_element(),
            row(t("Mark as read"), read, cx).into_any_element(),
            row(t("Pin"), flag, cx).into_any_element(),
            h_flex()
                .py_3()
                .justify_end()
                .gap_2()
                .child(cancel)
                .child(add)
                .into_any_element(),
        ];
        group(all, cx)
    }
}

impl Render for FiltersForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let last = match self.open {
            true => {
                let full = cx.look().size(560.0);
                let form = div()
                    .relative()
                    .w_full()
                    .child(self.form(cx))
                    .child(reveal(&self.page, self.opened));
                motion::unfold(form, "filter-form", full).into_any_element()
            }
            false => h_flex()
                .child(
                    plain_button("new-filter", t("New filter"))
                        .debug_selector(|| "new-filter".into())
                        .on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
                )
                .into_any_element(),
        };
        v_flex()
            .w_full()
            .gap_3()
            .children(self.list(cx))
            .child(last)
    }
}

#[cfg(test)]
impl FiltersForm {
    pub fn sender(&self, cx: &App) -> String {
        self.from.read(cx).value().to_string()
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::settings::Section;
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_filter_is_added_and_removed(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("ctrl-,");
        let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
        pane.update(cx, |pane, cx| pane.show(Section::Mail, cx));
        cx.run_until_parked();
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let count = |cx: &mut gpui::VisualTestContext| {
            model.read_with(cx, |model, _| model.settings.filters.len())
        };
        let form = pane.read_with(cx, |pane, _| pane.filters.clone().unwrap());
        // Without a text it would take all mail.
        form.update_in(cx, |form, window, cx| {
            form.mark_read = true;
            form.add(window, cx);
        });
        assert_eq!(count(cx), 0);
        form.update_in(cx, |form, window, cx| {
            form.from
                .update(cx, |field, cx| field.set_value("shop", window, cx));
            form.add(window, cx);
        });
        cx.run_until_parked();
        assert_eq!(count(cx), 1);
        crate::reader::tests::click("remove-filter", cx);
        assert_eq!(count(cx), 0);
    }

    #[test]
    fn a_filter_is_told_in_one_line() {
        let filter = Filter {
            from: "shop".into(),
            move_to: Destination::Archive,
            mark_read: true,
            ..Filter::default()
        };
        let names = [(Destination::Archive, "Archive".to_owned())];
        assert_eq!(
            describe(&filter, &names),
            "From \u{201c}shop\u{201d} \u{2192} Archive, Mark as read"
        );
        assert_eq!(
            describe(&filter, &[]),
            "From \u{201c}shop\u{201d} \u{2192} Folder that is gone, Mark as read"
        );
    }
}
