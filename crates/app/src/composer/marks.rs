//! Bold, italic, list and link. The marks stay in the text, faint, and
//! `barre_mime::to_html` turns them into formatting.

use barre_i18n::t;
use std::ops::Range;

use gpui::{Context, IntoElement, ParentElement, Styled, Window};
use gpui_component::h_flex;

use super::Composer;
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

/// Stands before an item of a list.
pub(super) const BULLET: &str = "• ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Bold,
    Italic,
    List,
    Link,
}

/// What replaces `range`, and what is selected afterwards.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub range: Range<usize>,
    pub text: String,
    pub select: Range<usize>,
}

impl Composer {
    pub(super) fn mark(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| {
            let change = apply(mark, &text.value(), text.selected_range());
            if let Some(change) = change {
                text.set_selected_range(change.range, cx);
                text.replace(change.text, window, cx);
                text.set_selected_range(change.select, cx);
            }
            text.focus(window, cx);
        });
    }

    pub(super) fn mark_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let all = [
            (Mark::Bold, "bold", IconName::Bold, t("Bold (Ctrl B)")),
            (
                Mark::Italic,
                "italic",
                IconName::Italic,
                t("Italic (Ctrl I)"),
            ),
            (Mark::List, "list", IconName::List, t("List")),
            (Mark::Link, "link", IconName::Link, t("Link")),
        ];
        h_flex().gap_1().children(all.map(|(mark, id, icon, name)| {
            icon_button(id, icon, crate::keys::named(name))
                .text_color(cx.look().ink_secondary)
                .on_click(cx.listener(move |this, _, window, cx| this.mark(mark, window, cx)))
        }))
    }
}

/// `None` if the selection does not fit the text.
fn apply(mark: Mark, text: &str, selected: Range<usize>) -> Option<Change> {
    match mark {
        Mark::Bold => around("**", text, selected),
        Mark::Italic => around("*", text, selected),
        Mark::List => list(text, selected),
        Mark::Link => link(text, selected),
    }
}

/// Puts a mark around each selected line, or takes it away again.
fn around(mark: &str, text: &str, selected: Range<usize>) -> Option<Change> {
    let inner = text.get(selected.clone())?;
    let bare = inner
        .strip_prefix(mark)
        .and_then(|rest| rest.strip_suffix(mark))
        // Bold is no italic.
        .filter(|bare| mark == "**" || !bare.starts_with('*'));
    let new = match bare {
        Some(bare) => bare.to_owned(),
        // A mark ends with its line.
        None => inner
            .split('\n')
            .map(|line| match line.trim() {
                "" if inner.is_empty() => format!("{mark}{mark}"),
                "" => line.to_owned(),
                // A space inside would undo the mark.
                word => line.replacen(word, &format!("{mark}{word}{mark}"), 1),
            })
            .collect::<Vec<_>>()
            .join("\n"),
    };
    let start = selected.start;
    let select = match inner.is_empty() {
        // Between the marks, to go on typing.
        true => start + mark.len()..start + mark.len(),
        false => start..start + new.len(),
    };
    Some(Change {
        range: selected,
        text: new,
        select,
    })
}

/// A line without its list mark.
fn bare(line: &str) -> &str {
    line.strip_prefix(BULLET)
        .or_else(|| line.strip_prefix("- "))
        .unwrap_or(line)
}

/// Makes the selected lines items, or lines again if they all are.
fn list(text: &str, selected: Range<usize>) -> Option<Change> {
    let start = text
        .get(..selected.start)?
        .rfind('\n')
        .map_or(0, |at| at + 1);
    let rest = text.get(selected.end..)?;
    let end = selected.end + rest.find('\n').unwrap_or(rest.len());
    let lines = text.get(start..end)?;
    let is_list = lines.lines().count() > 0 && lines.lines().all(|line| bare(line) != line);
    let new: Vec<_> = lines
        .split('\n')
        .map(|line| match is_list {
            true => bare(line).to_owned(),
            false => format!("{BULLET}{}", bare(line)),
        })
        .collect();
    let new = new.join("\n");
    let end = start + new.len();
    Some(Change {
        range: start..start + lines.len(),
        select: match selected.is_empty() {
            true => end..end,
            false => start..end,
        },
        text: new,
    })
}

/// Selects what is still missing: the address, or the text of the link.
fn link(text: &str, selected: Range<usize>) -> Option<Change> {
    const ADDRESS: &str = "https://";
    let inner = text.get(selected.clone())?.trim();
    let is_address = ["https://", "http://", "mailto:"]
        .iter()
        .any(|start| inner.starts_with(start));
    let (label, address) = match is_address {
        true => ("text", inner),
        false if inner.is_empty() => ("text", ADDRESS),
        false => (inner, ADDRESS),
    };
    let start = selected.start + 1;
    let after = start + label.len() + 2;
    let select = match label == inner {
        true => after + address.len()..after + address.len(),
        false => start..start + label.len(),
    };
    Some(Change {
        range: selected,
        text: format!("[{label}]({address})"),
        select,
    })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn the_keys_format_what_is_selected(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c tab tab tab");
        cx.simulate_input("Ten");
        cx.simulate_keystrokes("shift-home ctrl-b");
        let composing = composer(&shell, cx).unwrap();
        let draft = |cx: &mut gpui::VisualTestContext| {
            composing.update(cx, |composer, cx| composer.collect(cx).0.draft)
        };
        let bold = draft(cx);
        assert!(bold.text.starts_with("**Ten**"), "{}", bold.text);
        let html = bold.html.unwrap();
        assert!(
            html.starts_with("<div><strong>Ten</strong></div>"),
            "{html}"
        );
        // The same key takes it away, and without marks there is no HTML.
        cx.simulate_keystrokes("ctrl-b");
        assert_eq!(draft(cx).html, None);
        assert!(shell.read_with(cx, |shell, _| !shell.shows_folders()));
    }

    /// The text afterwards, with the selection in angle brackets.
    fn after(mark: Mark, marked: &str) -> String {
        let start = marked.find('<').unwrap();
        let end = marked.find('>').unwrap() - 1;
        let mut text = marked.replacen('<', "", 1).replacen('>', "", 1);
        let change = apply(mark, &text, start..end).unwrap();
        text.replace_range(change.range, &change.text);
        text.insert(change.select.end, '>');
        text.insert(change.select.start, '<');
        text
    }

    #[test]
    fn marks_go_around_the_words_and_away_again() {
        assert_eq!(
            after(Mark::Bold, "at <zehn Ühr> ok"),
            "at <**zehn Ühr**> ok"
        );
        assert_eq!(after(Mark::Bold, "at <**ten**> ok"), "at <ten> ok");
        assert_eq!(after(Mark::Italic, "<**ten**>"), "<***ten***>");
        assert_eq!(after(Mark::Italic, "a< b >c"), "a< *b* >c");
        assert_eq!(after(Mark::Bold, "a <>"), "a **<>**");
        assert_eq!(after(Mark::Bold, "<one\n\ntwo>"), "<**one**\n\n**two**>");
    }

    #[test]
    fn whole_lines_become_a_list() {
        assert_eq!(after(Mark::List, "a\nb<\nc>c\nd"), "a\n<• b\n• cc>\nd");
        assert_eq!(after(Mark::List, "<- b\n- c>"), "<b\nc>");
        assert_eq!(after(Mark::List, "a<>b"), "• ab<>");
    }

    #[test]
    fn a_link_asks_for_what_is_missing() {
        assert_eq!(after(Mark::Link, "see <map>"), "see [map](https://<>)");
        assert_eq!(
            after(Mark::Link, "<https://x.example>"),
            "[<text>](https://x.example)"
        );
        assert_eq!(after(Mark::Link, "<>"), "[<text>](https://)");
    }
}
