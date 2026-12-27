//! The snippets: a list, and one form for a new or a chosen one.

use barre_i18n::{t, tf};
use std::time::Instant;

use barre_core::protocol::Snippet;
use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Role, ScrollHandle, StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_component::{Sizable, h_flex, v_flex};

use super::page::{change, group, quiet, reveal};
use crate::list::one_line;
use crate::model::Model;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::area_menu;
use crate::ui::{field, icon_button, plain_button, quiet_button};

/// What is wrong with a name, as a sentence. `old` is the one being edited.
fn check(name: &str, text: &str, all: &[Snippet], old: Option<&str>) -> Result<(), String> {
    if name.is_empty() {
        Err(t("Give the snippet a name.").into())
    } else if name.chars().any(char::is_whitespace) {
        Err(t("Use one word as the name.").into())
    } else if text.trim().is_empty() {
        Err(t("Write the text of the snippet.").into())
    } else if all
        .iter()
        .any(|one| Some(one.name.as_str()) != old && one.name.to_lowercase() == name.to_lowercase())
    {
        Err(tf(
            "There is already a snippet named {name}.",
            &[("name", name)],
        ))
    } else {
        Ok(())
    }
}

pub struct SnippetsPane {
    model: Entity<Model>,
    name: Entity<InputState>,
    text: Entity<TextareaState>,
    /// The name of the snippet in the form. `None` for a new one.
    editing: Option<String>,
    error: Option<String>,
    /// The fields show only while a snippet is made or changed.
    open: bool,
    /// When they were opened, to scroll them into view.
    opened: Option<Instant>,
    /// The scrolling of the settings page.
    pub page: ScrollHandle,
    _model: Subscription,
    _enter: Subscription,
}

impl SnippetsPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).placeholder("thanks"));
        let text = cx.new(|cx| {
            let mut text =
                TextareaState::new(window, cx).placeholder(t("Thank you for your mail."));
            text.set_auto_grow(3, 10, cx);
            text
        });
        Self {
            _model: cx.observe(&model, |_, _, cx| cx.notify()),
            _enter: cx.subscribe_in(&name, window, |this, _, event, window, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.text.update(cx, |text, cx| text.focus(window, cx));
                }
            }),
            model,
            name,
            text,
            editing: None,
            error: None,
            open: false,
            opened: None,
            page: ScrollHandle::new(),
        }
    }

    fn fill(&mut self, snippet: Option<Snippet>, window: &mut Window, cx: &mut Context<Self>) {
        self.open = snippet.is_some();
        self.opened = self.open.then(Instant::now);
        self.editing = snippet.as_ref().map(|one| one.name.clone());
        self.error = None;
        let (name, text) = snippet.map_or_else(Default::default, |one| (one.name, one.text));
        self.name
            .update(cx, |field, cx| field.set_value(name, window, cx));
        self.text
            .update(cx, |field, cx| field.set_value(text, window, cx));
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        let text = self.text.read(cx).value().to_string();
        let all = &self.model.read(cx).settings.snippets;
        if let Err(error) = check(&name, &text, all, self.editing.as_deref()) {
            self.error = Some(error);
            cx.notify();
            return;
        }
        let old = self.editing.take();
        change(&self.model, cx, |settings| {
            let all = &mut settings.snippets;
            all.retain(|one| Some(&one.name) != old.as_ref());
            all.push(Snippet { name, text });
            all.sort_by_key(|one| one.name.to_lowercase());
        });
        self.fill(None, window, cx);
    }

    fn remove(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        change(&self.model, cx, |settings| {
            settings.snippets.retain(|one| one.name != name);
        });
        if self.editing.as_deref() == Some(name) {
            self.fill(None, window, cx);
        }
    }

    fn list(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let all = self.model.read(cx).settings.snippets.clone();
        if all.is_empty() {
            return None;
        }
        let look = *cx.look();
        let rows = all.into_iter().enumerate().map(|(at, snippet)| {
            let name = snippet.name.clone();
            let first = one_line(snippet.text.lines().next().unwrap_or_default());
            let words = v_flex()
                .flex_1()
                .min_w_0()
                .child(format!(";{}", one_line(&snippet.name)))
                .child(
                    div()
                        .truncate()
                        .text_size(look.text_small())
                        .text_color(look.ink_secondary)
                        .child(first),
                );
            let edit = plain_button(("edit-snippet", at), t("Edit"))
                .debug_selector(move || format!("edit-snippet-{at}"))
                .accessibility_label(tf("Edit {name}", &[("name", &snippet.name)]))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.fill(Some(snippet.clone()), window, cx);
                }));
            let remove = icon_button(("remove-snippet", at), IconName::Close, t("Remove"))
                .small()
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.remove(&name, window, cx);
                }));
            h_flex()
                .w_full()
                .min_h(look.size(52.0))
                .py_2()
                .gap_3()
                .child(words)
                .child(edit)
                .child(
                    div()
                        .debug_selector(move || format!("remove-snippet-{at}"))
                        .child(remove),
                )
        });
        Some(group(rows, cx))
    }
}

impl Render for SnippetsPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let error = self.error.clone().map(|error| {
            div()
                .id("snippet-error")
                .debug_selector(|| "snippet-error".into())
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error)
        });
        let cancel = quiet_button("cancel-snippet", t("Cancel"))
            .on_click(cx.listener(|this, _, window, cx| this.fill(None, window, cx)));
        let save = plain_button(
            "save-snippet",
            match self.editing {
                Some(_) => t("Save"),
                None => t("Add"),
            },
        )
        .debug_selector(|| "save-snippet".into())
        .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)));
        let form = v_flex()
            .w_full()
            .py_3()
            .gap_3()
            .child(quiet(t("While writing, type"), cx))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().text_size(look.text_body()).child(";"))
                    .child(div().flex_1().child(field(&self.name, t("Name"), cx))),
            )
            .child(quiet(t("and it turns into"), cx))
            .child(
                div()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(look.edge())
                    .bg(look.fill())
                    .child(
                        Textarea::new(&self.text)
                            .context_menu(area_menu(&self.text))
                            .appearance(false)
                            .aria_label(t("Text")),
                    ),
            )
            .children(error)
            .child(h_flex().justify_end().gap_2().child(cancel).child(save));
        let last = match self.open {
            true => {
                let full = look.size(300.0);
                let form = div()
                    .relative()
                    .w_full()
                    .child(group([form], cx))
                    .child(reveal(&self.page, self.opened));
                motion::unfold(form, "snippet-form", full).into_any_element()
            }
            false => h_flex()
                .child(
                    plain_button("new-snippet", t("New snippet"))
                        .debug_selector(|| "new-snippet".into())
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.fill(None, window, cx);
                            this.open = true;
                            this.opened = Some(Instant::now());
                            this.name.update(cx, |field, cx| field.focus(window, cx));
                        })),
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
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::reader::tests::click;
    use crate::settings::Section;
    use crate::shell::tests::open;

    #[test]
    fn a_name_is_one_word_and_used_once() {
        let all = [Snippet {
            name: "Danke".into(),
            text: "x".into(),
        }];
        assert!(check("", "x", &all, None).is_err());
        assert!(check("two words", "x", &all, None).is_err());
        assert!(check("new", " \n", &all, None).is_err());
        assert!(check("danke", "x", &all, None).is_err());
        assert_eq!(check("danke", "y", &all, Some("Danke")), Ok(()));
    }

    #[gpui::test]
    fn a_snippet_is_added_changed_and_removed(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        // Snippets are at the foot of their page.
        cx.simulate_resize(gpui::size(gpui::px(1600.0), gpui::px(2000.0)));
        cx.simulate_keystrokes("ctrl-,");
        let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
        pane.update(cx, |pane, cx| pane.show(Section::Mail, cx));
        cx.run_until_parked();
        let form = pane.read_with(cx, |pane, _| pane.snippets.clone().unwrap());
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let kept = |cx: &gpui::VisualTestContext| {
            model.read_with(cx, |model, _| model.settings.snippets.clone())
        };
        let write = |name: &'static str, text: &'static str, cx: &mut gpui::VisualTestContext| {
            form.update_in(cx, |form, window, cx| {
                form.name
                    .update(cx, |field, cx| field.set_value(name, window, cx));
                form.text
                    .update(cx, |field, cx| field.set_value(text, window, cx));
            });
            click("save-snippet", cx);
        };
        click("new-snippet", cx);
        write("thanks", "Thank you!", cx);
        click("new-snippet", cx);
        write("thanks", "Again", cx);
        assert!(cx.debug_bounds("snippet-error").is_some());
        assert_eq!(kept(cx).len(), 1);
        click("edit-snippet-0", cx);
        write("thanks", "Thanks a lot!", cx);
        assert_eq!(kept(cx)[0].text, "Thanks a lot!");
        assert_eq!(kept(cx).len(), 1);
        click("remove-snippet-0", cx);
        assert!(kept(cx).is_empty());
    }
}
