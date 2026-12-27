//! Offers people the user wrote to before, below the field for the recipient.

use barre_core::mime::Address;
use barre_core::protocol::Command;
use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Role, StatefulInteractiveElement, Styled, Window, deferred, div, px,
};
use gpui_component::input::{
    Enter, Escape, IndentInline, InputEvent, InputState, MoveDown, MoveUp,
};
use gpui_component::{h_flex, v_flex};

use super::recipients::last_entry;
use super::{Composer, format_recipients, is_address};
use crate::list::one_line;
use crate::theme::{ActiveLook, concentric};

/// The corners of the list.
const ROUND: f32 = 12.0;

/// What the user is typing as the last recipient of a field.
pub(super) struct Typing {
    field: Entity<InputState>,
    words: String,
    /// `None` while the words are a whole address already. `Enter` or `Tab`
    /// must not swap that for another one.
    chosen: Option<usize>,
}

impl Composer {
    /// A field for people changed or lost the focus.
    pub(super) fn on_people(
        &mut self,
        field: &Entity<InputState>,
        event: &InputEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let value = field.read(cx).value();
                let (_, words) = last_entry(&value);
                self.typing = (!words.is_empty()).then(|| Typing {
                    field: field.clone(),
                    words: words.to_owned(),
                    chosen: (!is_address(words)).then_some(0),
                });
                if !words.is_empty() {
                    self.model.read(cx).send(Command::Suggest(words.to_owned()));
                }
            }
            InputEvent::Blur => self.typing = None,
            _ => return,
        }
        cx.notify();
    }

    /// Who is offered for this field. Empty until the engine has answered.
    fn offered(&self, field: &Entity<InputState>, cx: &Context<Self>) -> Vec<Address> {
        let Some(typing) = self.typing.as_ref().filter(|one| one.field == *field) else {
            return Vec::new();
        };
        let (asked, people) = &self.model.read(cx).suggested;
        if *asked != typing.words {
            return Vec::new();
        }
        let is_there = |one: &&Address| !one.email.eq_ignore_ascii_case(&typing.words);
        people.iter().filter(is_there).cloned().collect()
    }

    /// Moves the choice. False if nothing is offered.
    fn step(&mut self, field: &Entity<InputState>, down: bool, cx: &mut Context<Self>) -> bool {
        let count = self.offered(field, cx).len();
        let Some(typing) = self.typing.as_mut().filter(|_| count > 0) else {
            return false;
        };
        typing.chosen = Some(match (typing.chosen, down) {
            (None, true) => 0,
            (None, false) => count - 1,
            (Some(at), true) => (at + 1) % count,
            (Some(at), false) => at.checked_sub(1).unwrap_or(count - 1),
        });
        cx.notify();
        true
    }

    /// Writes the chosen person into the field. False if nobody is chosen.
    fn accept(
        &mut self,
        field: &Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let people = self.offered(field, cx);
        let chosen = self.typing.as_ref().and_then(|typing| typing.chosen);
        let Some(person) = chosen.and_then(|at| people.get(at)) else {
            return false;
        };
        let text = format!("{}, ", format_recipients(std::slice::from_ref(person)));
        self.typing = None;
        field.update(cx, |field, cx| {
            let value = field.value();
            let (start, _) = last_entry(&value);
            field.set_selected_range(start..value.len(), cx);
            field.replace(text, window, cx);
            field.focus(window, cx);
        });
        cx.notify();
        true
    }

    /// Puts the list below a field, and lets the keys work it.
    pub(super) fn with_people(
        &self,
        row: Div,
        field: &Entity<InputState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let people = self.offered(field, cx);
        let here = [(); 5].map(|()| field.clone());
        let [up, down, enter, tab, escape] = here;
        row.relative()
            .capture_action(cx.listener(move |this, _: &MoveUp, _, cx| {
                if this.step(&up, false, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(move |this, _: &MoveDown, _, cx| {
                if this.step(&down, true, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(move |this, key: &Enter, window, cx| {
                if !key.secondary && this.accept(&enter, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(move |this, _: &IndentInline, window, cx| {
                if this.accept(&tab, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(move |this, _: &Escape, _, cx| {
                if !this.offered(&escape, cx).is_empty() {
                    this.typing = None;
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .when(!people.is_empty(), |row| {
                row.child(deferred(self.people_list(field, &people, cx)).with_priority(1))
            })
    }

    fn people_list(
        &self,
        field: &Entity<InputState>,
        people: &[Address],
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let chosen = self.typing.as_ref().and_then(|typing| typing.chosen);
        let rows = people.iter().enumerate().map(|(at, person)| {
            let field = field.clone();
            let name = person.name.as_deref().map(one_line).unwrap_or_default();
            let email = one_line(&person.email);
            h_flex()
                .id(("person", at))
                .role(Role::ListItem)
                .aria_label(match name.is_empty() {
                    true => email.clone(),
                    false => format!("{name}, {email}"),
                })
                .aria_selected(chosen == Some(at))
                .h(look.size(34.0))
                .flex_none()
                .px_3()
                .gap_3()
                .rounded(concentric(ROUND, 4.0))
                .when(chosen == Some(at), |row| row.bg(look.selected))
                .hover(|row| row.bg(look.selected))
                // The field keeps the focus. Losing it would close the list
                // before the click counts.
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
                .on_click(cx.listener(move |this, _, window, cx| {
                    if let Some(typing) = &mut this.typing {
                        typing.chosen = Some(at);
                    }
                    this.accept(&field, window, cx);
                }))
                .when(!name.is_empty(), |row| {
                    row.child(
                        div()
                            .max_w(look.size(200.0))
                            .flex_none()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(look.ink_secondary)
                        .child(email),
                )
        });
        v_flex()
            .id("people")
            .role(Role::List)
            .aria_label(t("People you wrote to"))
            .occlude()
            .absolute()
            // Below the card the sheet ends.
            .map(|list| match self.small {
                true => list.bottom_full(),
                false => list.top_full(),
            })
            .left(look.size(super::fields::LABEL))
            .right_0()
            .p_1()
            .rounded(px(ROUND))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .text_size(look.text())
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    fn to(composer: &Entity<Composer>, cx: &VisualTestContext) -> String {
        composer.read_with(cx, |composer, cx| composer.to.read(cx).value().to_string())
    }

    #[gpui::test]
    fn a_name_is_completed_by_keyboard(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        cx.simulate_input("a@x.com, mia");
        cx.run_until_parked();
        let composing = composer(&shell, cx).unwrap();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(
            to(&composing, cx),
            "a@x.com, Mia Berger <mia@example.com>, "
        );
        // Another one follows without a click.
        cx.simulate_input("b@x.com");
        assert!(to(&composing, cx).ends_with(">, b@x.com"));
    }

    #[gpui::test]
    fn arrows_choose_and_escape_closes_only_the_list(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        cx.simulate_input("m");
        cx.run_until_parked();
        let composing = composer(&shell, cx).unwrap();
        let state = |cx: &mut VisualTestContext| {
            composing.update(cx, |composer, cx| {
                let field = composer.to.clone();
                let chosen = composer.typing.as_ref().and_then(|typing| typing.chosen);
                (composer.offered(&field, cx).len(), chosen)
            })
        };
        let (count, first) = state(cx);
        assert!(count > 1 && first == Some(0), "{count}");
        cx.simulate_keystrokes("down");
        assert_eq!(state(cx).1, Some(1));
        cx.simulate_keystrokes("up up");
        assert_eq!(state(cx).1, Some(count - 1));
        cx.simulate_keystrokes("escape");
        assert_eq!(state(cx).0, 0);
        assert!(composer(&shell, cx).is_some());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(composer(&shell, cx).is_none());
    }

    #[gpui::test]
    fn a_whole_address_is_not_swapped(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        // The start of "mia@example.com", and a good address by itself.
        cx.simulate_input("mia@example.co");
        cx.run_until_parked();
        cx.simulate_keystrokes("enter tab");
        assert_eq!(to(&composer(&shell, cx).unwrap(), cx), "mia@example.co");
    }
}
