//! Keeps everything in its own place, so that no text can lie over a link and name
//! another target.

use blitz_dom::{BaseDocument, CopyStyleGetters, NodeData, NodeId};
use style::counter_style::CounterStyle;
use style::properties::ComputedValues;
use style::values::computed::Length;
use style::values::computed::Margin;
use style::values::generics::font::LineHeight;
use style::values::generics::length::GenericMargin;
use style::values::specified::box_::DisplayInside;

use crate::Fix;
use crate::shown::size_of_text;

/// Lines that stand closer than this lie on top of each other.
const TIGHTEST: f32 = 0.7;
/// Headlines set their letters a little closer, by a part of their size. Every letter
/// is wider than that, so no text moves back.
const CLOSEST: f32 = -0.05;

/// These win over the mail. Text that only a style sheet adds, or that is written
/// backwards, would escape the check of the links. Only the font of `html` gives way
/// to the mail: text without one is sans serif, as in Gmail and iCloud.
pub const RULES: &str = "
html { font-family: Arial, Helvetica, sans-serif; }
* {
    position: static !important;
    transform: none !important;
    translate: none !important;
    rotate: none !important;
    scale: none !important;
    text-indent: 0 !important;
    unicode-bidi: normal !important;
    animation: none !important;
    transition: none !important;
}
*::before, *::after { content: none !important; }
";

/// What a rule cannot say.
pub fn straighten(document: &BaseDocument) -> Vec<Fix> {
    let mut fixes = Vec::new();
    let all = document.query_selector_all("body, body *");
    for id in all.unwrap_or_default() {
        let Some(node) = document.get_node(id) else {
            continue;
        };
        let Some(style) = node.primary_styles() else {
            continue;
        };
        let sides = [
            ("margin-top", style.get_margin().margin_top.clone()),
            ("margin-right", style.get_margin().margin_right.clone()),
            ("margin-bottom", style.get_margin().margin_bottom.clone()),
            ("margin-left", style.get_margin().margin_left.clone()),
        ];
        let back = sides.into_iter().filter(|(_, margin)| goes_back(margin));
        fixes.extend(back.map(|(side, _)| (id, side, "0".to_owned())));
        let text = style.get_inherited_text();
        let size = Length::new(size_of_text(&style));
        let least = size.px() * CLOSEST;
        if text.letter_spacing.0.resolve(size).px() < least {
            fixes.push((id, "letter-spacing", "0".to_owned()));
        }
        if text.word_spacing.resolve(size).px() < least {
            fixes.push((id, "word-spacing", "0".to_owned()));
        }
        // The mark of a list would be text that is in no element.
        if let Some(mark) = safe_mark(&style.get_list().list_style_type.0) {
            fixes.push((id, "list-style-type", mark.to_owned()));
        }
        let inside = style.clone_display().inside();
        if !has_words(document, &node.children) {
            continue;
        }
        if inside == DisplayInside::Contents {
            // Without a box of its own, its text is bare text of the box around it.
            fixes.push((id, "display", "inline".to_owned()));
        }
        if is_squeezed(&style) {
            fixes.push((id, "line-height", "1".to_owned()));
        }
        // Bare text beside a link in the same cell has no box that could be compared.
        if matches!(inside, DisplayInside::Flex | DisplayInside::Grid) {
            fixes.push((id, "display", "block".to_owned()));
        }
    }
    fixes
}

fn goes_back(margin: &Margin) -> bool {
    let GenericMargin::LengthPercentage(size) = margin else {
        return false;
    };
    let length = size.to_length().map(|length| length.px());
    let share = size.to_percentage().map(|share| share.0);
    // A calculated one can be anything.
    length.or(share).is_none_or(|size| size < 0.0)
}

fn is_squeezed(style: &ComputedValues) -> bool {
    let size = size_of_text(style);
    let line = match style.clone_line_height() {
        LineHeight::Normal => return false,
        LineHeight::Number(times) => times.0 * size,
        LineHeight::Length(length) => length.0.px(),
    };
    line < size * TIGHTEST
}

/// What stands in for a mark that could spell a name. Counted in letters, a large
/// number is a word.
fn safe_mark(mark: &CounterStyle) -> Option<&'static str> {
    match mark {
        CounterStyle::None => None,
        CounterStyle::Name(name) => {
            let plain = ["disc", "circle", "square", "decimal"];
            (!plain.contains(&&*name.0)).then_some("decimal")
        }
        CounterStyle::String(_) | CounterStyle::Symbols { .. } => Some("disc"),
    }
}

fn has_words(document: &BaseDocument, children: &[NodeId]) -> bool {
    children.iter().any(|&id| {
        document.get_node(id).is_some_and(|node| match &node.data {
            NodeData::Text(text) => !text.content.trim().is_empty(),
            _ => false,
        })
    })
}
