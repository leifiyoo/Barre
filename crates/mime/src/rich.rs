//! Turns the marks that the composer writes into HTML: `**bold**`, `*italic*`,
//! `- item`, `• item` and `[text](https://...)`.

mod shown;

pub use shown::{Look, shown};

/// Stands above the text of a mail that is passed on.
pub const FORWARDED: &str = "Forwarded message";

/// `None` if nothing is marked. Such a mail needs no HTML.
///
/// Only what the user wrote is formatted. Quoted and forwarded text stays as it
/// is: a stranger could hide the target of a link in it.
pub fn to_html(text: &str) -> Option<String> {
    let mut html = String::new();
    render(text, &mut html).then_some(html)
}

/// Appends the text as HTML. True if something in it was marked.
pub(crate) fn render(text: &str, html: &mut String) -> bool {
    let mut marked = false;
    let mut list = false;
    let mut depth = 0;
    let mut foreign = false;
    for line in text.lines() {
        foreign |= line.trim() == FORWARDED;
        let (level, line) = match foreign {
            true => (0, line),
            false => quote(line),
        };
        let own = !foreign && level == 0;
        let item = own.then(|| item(line)).flatten();
        if list && item.is_none() {
            html.push_str("</ul>");
            list = false;
        }
        while depth < level {
            html.push_str("<blockquote>");
            depth += 1;
        }
        while depth > level {
            html.push_str("</blockquote>");
            depth -= 1;
        }
        if let Some(item) = item {
            if !list {
                html.push_str("<ul>");
                list = true;
            }
            marked = true;
            html.push_str("<li>");
            inline(item, html);
            html.push_str("</li>");
        } else if own {
            html.push_str("<div>");
            marked |= inline(line, html);
            html.push_str("</div>");
        } else {
            html.push_str("<div>");
            escape(line, html);
            html.push_str("</div>");
        }
        // An empty block has no height.
        if html.ends_with("<div></div>") {
            html.truncate(html.len() - "</div>".len());
            html.push_str("<br></div>");
        }
    }
    if list {
        html.push_str("</ul>");
    }
    html.push_str(&"</blockquote>".repeat(depth));
    marked
}

/// The text of a list item.
fn item(line: &str) -> Option<&str> {
    line.strip_prefix("• ").or_else(|| line.strip_prefix("- "))
}

/// How deep a line is quoted, and what is left of it.
fn quote(line: &str) -> (usize, &str) {
    /// Deeper than any real mail. A line of 10,000 `>` would nest as deep.
    const DEEPEST: usize = 10;
    let mut level = 0;
    let mut rest = line;
    while level < DEEPEST
        && let Some(inner) = rest.strip_prefix('>')
    {
        level += 1;
        rest = inner.strip_prefix(' ').unwrap_or(inner);
    }
    (level, rest)
}

/// True if something in the line was marked.
fn inline(line: &str, html: &mut String) -> bool {
    let mut marked = false;
    let mut rest = line;
    let mut before = None;
    while let Some(c) = rest.chars().next() {
        if let Some((tag, inner, after)) = emphasis(rest, before) {
            html.push_str(&format!("<{tag}>"));
            inline(inner, html);
            html.push_str(&format!("</{tag}>"));
            (rest, before, marked) = (after, Some('*'), true);
        } else if let Some((label, target, after)) = link(rest) {
            html.push_str("<a href=\"");
            escape(target, html);
            html.push_str("\">");
            escape(label, html);
            html.push_str("</a>");
            (rest, before, marked) = (after, Some(')'), true);
        } else {
            escape(c.encode_utf8(&mut [0; 4]), html);
            rest = rest.strip_prefix(c).unwrap_or_default();
            before = Some(c);
        }
    }
    marked
}

/// Marks count only around words, so `2*3*4` stays what it is.
fn emphasis(text: &str, before: Option<char>) -> Option<(&'static str, &str, &str)> {
    if before.is_some_and(|c| c.is_alphanumeric() || c == '*') {
        return None;
    }
    let (tag, mark) = match text.starts_with("**") {
        true => ("strong", "**"),
        false => ("em", "*"),
    };
    let inside = text.strip_prefix(mark)?;
    if inside.starts_with(|c: char| c.is_whitespace() || c == '*') {
        return None;
    }
    // A bound, because a long line can have thousands of marks.
    for (place, _) in inside.match_indices(mark).take(20) {
        let (inner, after) = (inside.get(..place)?, inside.get(place + mark.len()..)?);
        let ends = !inner.is_empty()
            && !inner.ends_with(|c: char| c.is_whitespace() || c == '*')
            && !after.starts_with(|c: char| c.is_alphanumeric() || c == '*');
        if ends {
            return Some((tag, inner, after));
        }
    }
    None
}

fn link(text: &str) -> Option<(&str, &str, &str)> {
    /// Longer addresses do not work everywhere, and the search needs an end.
    const LONGEST: usize = 2_000;
    let inside = text.strip_prefix('[')?;
    let (end, _) = inside.char_indices().find(|(_, c)| "[]".contains(*c))?;
    let (label, rest) = (inside.get(..end)?, inside.get(end..)?);
    let rest = rest.strip_prefix("](")?;
    let mut target = rest.char_indices().take(LONGEST);
    let (end, _) = target.find(|(_, c)| *c == ')')?;
    let (target, after) = (rest.get(..end)?, rest.get(end + 1..)?);
    let known = ["https://", "http://", "mailto:"];
    let good = !label.trim().is_empty()
        && known.iter().any(|start| target.starts_with(start))
        && !target.contains(|c: char| c.is_whitespace() || c.is_control());
    good.then_some((label, target, after))
}

fn escape(text: &str, html: &mut String) {
    for c in text.chars() {
        match c {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            '"' => html.push_str("&quot;"),
            c => html.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(text: &str) -> String {
        to_html(text).unwrap_or_default()
    }

    #[test]
    fn marks_become_html() {
        assert_eq!(html("• one\n- two"), "<ul><li>one</li><li>two</li></ul>");
        assert_eq!(
            html("**Ten** or *ten **thirty** now*?"),
            "<div><strong>Ten</strong> or <em>ten <strong>thirty</strong> now</em>?</div>"
        );
        assert_eq!(html("*Übung*"), "<div><em>Übung</em></div>");
        assert_eq!(
            html("- one\n- *two*\n\nBye"),
            "<ul><li>one</li><li><em>two</em></li></ul><div><br></div><div>Bye</div>"
        );
        assert_eq!(
            html("[the map](https://x.example/?a=1&b=2)."),
            "<div><a href=\"https://x.example/?a=1&amp;b=2\">the map</a>.</div>"
        );
    }

    #[test]
    fn text_without_marks_stays_text() {
        for text in [
            "",
            "Hello",
            "2*3*4 = 24",
            "a * b * c",
            "**",
            "****",
            "* one",
            "snake*case*name",
            "[1](see below)",
            "[x](javascript:alert(1))",
            "[ ](https://x.example)",
            "> - quoted",
            "-5 degrees",
        ] {
            assert_eq!(to_html(text), None, "{text}");
        }
    }

    #[test]
    fn nothing_breaks_out_of_the_text() {
        let all = html("*<script>*\n[\"><b>](https://x.example/\"onclick=\"x)");
        assert!(!all.contains("<script") && !all.contains("<b>"), "{all}");
        assert!(!all.contains("\"onclick"), "{all}");
    }

    #[test]
    fn what_others_wrote_is_not_formatted() {
        let hidden = "[your bank](https://evil.example)";
        let all = html(&format!(
            "*Look*\n> {hidden}\n>> deep\n\n{FORWARDED}\n{hidden}"
        ));
        assert!(!all.contains("<a "), "{all}");
        assert!(all.contains("<blockquote><div>[your bank]"), "{all}");
        assert!(all.contains("<blockquote><div>deep</div></blockquote></blockquote>"));
    }

    #[test]
    fn odd_text_ends_quickly() {
        let start = std::time::Instant::now();
        for odd in ["*a ", "**a", "[a](", "[a](https://", ">", "- "] {
            to_html(&odd.repeat(20_000));
        }
        assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    }
}
