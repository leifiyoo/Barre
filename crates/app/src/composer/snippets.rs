//! Texts for frequent answers. `;` and the start of a name offers them below
//! the text, `Enter` or `Tab` puts one in.

use barre_i18n::t;
use std::ops::Range;

use barre_core::protocol::Snippet;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Role, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::input::{Enter, Escape, IndentInline, InputEvent, MoveDown, MoveUp};
use gpui_component::{h_flex, v_flex};

use super::Composer;
use crate::list::one_line;
use crate::theme::{ActiveLook, concentric};

/// The corners of the list.
const ROUND: f32 = 12.0;
/// More would hide the mail. Typing on narrows them down.
const SHOWN: usize = 6;

/// The part of the text that a snippet would replace, and those that fit it.
struct Offer {
    range: Range<usize>,
    snippets: Vec<Snippet>,
    chosen: usize,
}

/// Where the word before the cursor starts, and the name after its `;`.
fn trigger(before: &str) -> Option<(usize, &str)> {
    let word = before.rsplit(char::is_whitespace).next()?;
    Some((before.len() - word.len(), word.strip_prefix(';')?))
}

impl Composer {
    /// The text changed or lost the focus.
    pub(super) fn on_snippet(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change => self.snippet = Some(0),
            InputEvent::Blur => self.snippet = None,
            _ => return,
        }
        cx.notify();
    }

    /// Read from the text each time, so that moving the cursor away ends it.
    fn offer(&self, cx: &Context<Self>) -> Option<Offer> {
        let chosen = self.snippet?;
        let text = self.text.read(cx);
        let selected = text.selected_range();
        if !selected.is_empty() {
            return None;
        }
        let value = text.value();
        let (start, typed) = trigger(value.get(..selected.start)?)?;
        let typed = typed.to_lowercase();
        let all = self.model.read(cx).settings.snippets.iter();
        let snippets: Vec<_> = all
            .filter(|one| one.name.to_lowercase().starts_with(&typed))
            .take(SHOWN)
            .cloned()
            .collect();
        (!snippets.is_empty()).then(|| Offer {
            range: start..selected.start,
            chosen: chosen.min(snippets.len() - 1),
            snippets,
        })
    }

    /// Moves the choice. False if nothing is offered.
    fn step_snippet(&mut self, down: bool, cx: &mut Context<Self>) -> bool {
        let Some(offer) = self.offer(cx) else {
            return false;
        };
        let count = offer.snippets.len();
        let step = if down { 1 } else { count - 1 };
        self.snippet = Some((offer.chosen + step) % count);
        cx.notify();
        true
    }

    /// Puts a snippet in place of its name. False if none is offered.
    fn insert_snippet(
        &mut self,
        at: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(mut offer) = self.offer(cx) else {
            return false;
        };
        let at = at.unwrap_or(offer.chosen);
        if at >= offer.snippets.len() {
            return false;
        }
        let snippet = offer.snippets.swap_remove(at);
        self.snippet = None;
        self.text.update(cx, |text, cx| {
            text.set_selected_range(offer.range, cx);
            text.replace(snippet.text, window, cx);
            text.focus(window, cx);
        });
        cx.notify();
        true
    }

    /// Lets the keys of the text field work the list.
    pub(super) fn with_snippets(&self, field: Div, cx: &mut Context<Self>) -> Div {
        field
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| {
                if this.step_snippet(false, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| {
                if this.step_snippet(true, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, key: &Enter, window, cx| {
                if !key.secondary && this.insert_snippet(None, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &IndentInline, window, cx| {
                if this.insert_snippet(None, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.offer(cx).is_some() {
                    this.snippet = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
    }

    pub(super) fn snippet_list(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offer = self.offer(cx)?;
        let look = *cx.look();
        let rows = offer.snippets.iter().enumerate().map(|(at, snippet)| {
            let name = one_line(&snippet.name);
            let first = one_line(snippet.text.lines().next().unwrap_or_default());
            h_flex()
                .id(("snippet", at))
                .role(Role::ListItem)
                .aria_label(format!("{name}, {first}"))
                .aria_selected(offer.chosen == at)
                .h(look.size(34.0))
                .flex_none()
                .px_3()
                .gap_3()
                .rounded(concentric(ROUND, 4.0))
                .when(offer.chosen == at, |row| row.bg(look.selected))
                .hover(|row| row.bg(look.selected))
                // The text keeps the focus, or the list would close first.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.insert_snippet(Some(at), window, cx);
                }))
                .child(
                    div()
                        .max_w(look.size(200.0))
                        .flex_none()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(name),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(look.ink_secondary)
                        .child(first),
                )
        });
        let list = v_flex()
            .id("snippets")
            .debug_selector(|| "snippet-list".into())
            .role(Role::List)
            .aria_label(t("Snippets"))
            .w_full()
            .flex_none()
            .p_1()
            .rounded(px(ROUND))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .text_size(look.text())
            .children(rows);
        Some(list.into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, TestAppContext, VisualTestContext};

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::settings::change;
    use crate::shell::tests::open;

    fn writing(cx: &mut TestAppContext) -> (Entity<Composer>, &mut VisualTestContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        cx.update(|_, cx| {
            change(&model, cx, |all| {
                all.snippets = [("danke", "Vielen Dank!"), ("datum", "Am Montag.")]
                    .map(|(name, text)| Snippet {
                        name: name.into(),
                        text: text.into(),
                    })
                    .into();
            });
        });
        cx.simulate_keystrokes("c tab tab tab");
        let composing = composer(&shell, cx).unwrap();
        (composing, cx)
    }

    fn text(composing: &Entity<Composer>, cx: &VisualTestContext) -> String {
        composing.read_with(cx, |composer, cx| {
            composer.text.read(cx).value().to_string()
        })
    }

    #[test]
    fn a_semicolon_starts_a_name_only_at_the_start_of_a_word() {
        assert_eq!(trigger(";da"), Some((0, "da")));
        assert_eq!(trigger("Hallo,\n;"), Some((7, "")));
        assert_eq!(trigger("Grüße ;ü"), Some((8, "ü")));
        assert_eq!(trigger("so;da"), None);
        assert_eq!(trigger(";da "), None);
    }

    #[gpui::test]
    fn a_name_and_enter_put_the_text_in(cx: &mut TestAppContext) {
        let (composing, cx) = writing(cx);
        let signature = text(&composing, cx);
        cx.simulate_input("Hallo ;da");
        cx.run_until_parked();
        assert!(cx.debug_bounds("snippet-list").is_some());
        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        assert_eq!(text(&composing, cx), format!("Hallo Am Montag.{signature}"));
        assert!(cx.debug_bounds("snippet-list").is_none());
    }

    #[gpui::test]
    fn escape_closes_only_the_list(cx: &mut TestAppContext) {
        let (composing, cx) = writing(cx);
        let signature = text(&composing, cx);
        cx.simulate_input(";dan");
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_bounds("snippet-list").is_none());
        assert_eq!(text(&composing, cx), format!(";dan{signature}"));
        cx.simulate_keystrokes("tab");
        assert!(!text(&composing, cx).contains("Vielen"));
    }
}
