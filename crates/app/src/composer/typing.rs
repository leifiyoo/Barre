//! What the text field does while a mail is written: it shows the marks as
//! formatting, and it goes on with a list by itself.

use barre_core::mime::{Look, shown};
use gpui::{Context, FontStyle, FontWeight, HighlightStyle, UnderlineStyle, Window, px};
use gpui_component::input::TextDecoration;

use super::Composer;
use super::marks::{BULLET, Change};

/// What to change after `new` was typed, with the cursor behind it. `None` if
/// the text stays as it is.
fn typed(old: &str, new: &str, cursor: usize) -> Option<Change> {
    // Only one key that was just typed counts, not a paste or an undo.
    let (before, after) = (new.get(..cursor)?, new.get(cursor..)?);
    let key = before.chars().next_back()?;
    let head = before.get(..before.len() - key.len_utf8())?;
    if old.len() != head.len() + after.len() || !old.starts_with(head) || !old.ends_with(after) {
        return None;
    }
    let line = |text: &str| text.rfind('\n').map_or(0, |at| at + 1);
    let change = |from: usize, text: &str| Change {
        range: from..cursor,
        text: text.to_owned(),
        select: from + text.len()..from + text.len(),
    };
    match key {
        ' ' => {
            let start = line(before);
            matches!(before.get(start..)?, "- " | "* ").then(|| change(start, BULLET))
        }
        '\n' => {
            let start = line(head);
            match head.get(start..)?.strip_prefix(BULLET)? {
                // Enter on an empty item ends the list.
                "" => Some(change(start, "")),
                _ => Some(change(cursor, BULLET)),
            }
        }
        _ => None,
    }
}

fn style(look: Look) -> HighlightStyle {
    let mut style = HighlightStyle::default();
    match look {
        Look::Bold => style.font_weight = Some(FontWeight::BOLD),
        Look::Italic => style.font_style = Some(FontStyle::Italic),
        Look::Link => {
            style.underline = Some(UnderlineStyle {
                thickness: px(1.0),
                ..UnderlineStyle::default()
            });
        }
        Look::Mark => style.fade_out = Some(0.6),
    }
    style
}

impl Composer {
    /// After every change of the text.
    pub(super) fn on_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.last, self.text.read(cx).value());
        let change = {
            let text = self.text.read(cx);
            match text.selected_range().is_empty() {
                true => typed(&old, &self.last, text.cursor()),
                false => None,
            }
        };
        if let Some(change) = change {
            self.text.update(cx, |text, cx| {
                text.set_selected_range(change.range, cx);
                text.replace(change.text, window, cx);
                text.set_selected_range(change.select, cx);
            });
            self.last = self.text.read(cx).value();
        }
        self.show_marks(cx);
    }

    /// Makes bold text bold, and so on, in the field.
    pub(super) fn show_marks(&mut self, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| {
            let marks = shown(&text.value()).into_iter();
            let marks = marks.map(|(range, look)| TextDecoration::new(range, style(look)));
            text.set_decorations(marks.collect(), cx);
        });
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_list_looks_like_one_and_goes_on(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c tab tab tab");
        cx.simulate_input("- ");
        cx.simulate_input("one");
        cx.simulate_keystrokes("enter");
        cx.simulate_input("**two**");
        // Twice on an empty item ends it.
        cx.simulate_keystrokes("enter enter");
        cx.simulate_input("Bye");
        let writing = composer(&shell, cx).unwrap();
        writing.read_with(cx, |composer, cx| {
            let text = composer.text.read(cx);
            let value = text.value();
            assert!(value.starts_with("• one\n• **two**\nBye"), "{value}");
            assert!(!text.decorations().is_empty());
        });
    }

    #[test]
    fn only_a_typed_key_changes_the_text() {
        let text = |old, new: &str| typed(old, new, new.len()).map(|change| change.text);
        assert_eq!(text("-", "- "), Some(BULLET.to_owned()));
        assert_eq!(text("• a", "• a\n"), Some(BULLET.to_owned()));
        assert_eq!(text("• ", "• \n"), Some(String::new()));
        // Pasted, not typed.
        assert_eq!(text("", "- "), None);
        assert_eq!(text("> -", "> - "), None);
        assert_eq!(text("a", "a\n"), None);
    }
}
