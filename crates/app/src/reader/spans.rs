use std::ops::Range;
use std::rc::Rc;

use barre_core::mime::{Link, Span};
use barre_core::protocol::ConfirmLinks;
use gpui::prelude::FluentBuilder;
use gpui::{
    Div, FontStyle, FontWeight, HighlightStyle, InteractiveElement, InteractiveText, ParentElement,
    Role, SharedString, Stateful, StatefulInteractiveElement, StrikethroughStyle, Styled,
    StyledText, UnderlineStyle, combine_highlights, div, px, transparent_black,
};
use gpui_base::SelectableText;
use gpui_component::tooltip::Tooltip;

use super::links;
use super::menu::{Pointed, Thing};
use crate::theme::Look;

/// The text of `spans`, where which look applies, and where the links are.
pub struct Line {
    pub text: String,
    pub highlights: Vec<(Range<usize>, HighlightStyle)>,
    pub links: Vec<(Range<usize>, Link)>,
}

pub fn line(spans: &[Span], look: &Look) -> Line {
    let mut line = Line {
        text: String::new(),
        highlights: Vec::new(),
        links: Vec::new(),
    };
    for span in spans {
        let start = line.text.len();
        line.text.push_str(&span.text);
        let range = start..line.text.len();
        if range.is_empty() {
            continue;
        }
        let style = style(span, look);
        if style != HighlightStyle::default() {
            line.highlights.push((range.clone(), style));
        }
        if let Some(link) = &span.link {
            line.links.push((range, link.clone()));
        }
    }
    line
}

fn style(span: &Span, look: &Look) -> HighlightStyle {
    let linked = span.link.is_some();
    HighlightStyle {
        font_weight: span.bold.then_some(FontWeight::SEMIBOLD),
        font_style: span.italic.then_some(FontStyle::Italic),
        color: linked.then_some(look.link),
        background_color: span.code.then_some(look.selected),
        underline: span.underline.then_some(UnderlineStyle {
            thickness: px(1.0),
            ..Default::default()
        }),
        strikethrough: span.strike.then_some(StrikethroughStyle {
            thickness: px(1.0),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// Text that can be selected and whose links can be clicked.
///
/// The selectable text of `gpui-base` knows no links. So a second, invisible
/// copy of the same text lies on top and takes the clicks. Neither reaches a
/// screen reader, so the place around them carries the text.
pub fn text(
    spans: &[Span],
    order: u64,
    confirm: ConfirmLinks,
    pointed: &Pointed,
    look: &Look,
    found: Vec<(Range<usize>, HighlightStyle)>,
) -> Stateful<Div> {
    let Line {
        text,
        highlights,
        links,
    } = line(spans, look);
    let text = SharedString::from(text);
    let shown = SelectableText::new(("text", order), text.clone())
        .highlights(combine_highlights(highlights.clone(), found).collect::<Vec<_>>())
        .document_order(order);
    div()
        .id(("paragraph", order))
        .role(Role::Label)
        // Windows names a text by its value and a heading by its label.
        .aria_label(text.clone())
        .aria_value(text.clone())
        .relative()
        .w_full()
        .child(shown)
        .when(!links.is_empty(), |place| {
            // Same weights, so that both copies break in the same places.
            let hidden = highlights.into_iter().map(|(range, style)| {
                let unseen = HighlightStyle {
                    color: Some(transparent_black()),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    ..style
                };
                (range, unseen)
            });
            let ranges = links.iter().map(|(range, _)| range.clone()).collect();
            let links = Rc::new(links);
            let hovered = links.clone();
            let (under, pointed) = (links.clone(), pointed.clone());
            let copy = div().absolute().inset_0();
            let copy = copy.debug_selector(|| "links".into());
            place.child(
                copy.text_color(transparent_black()).child(
                    InteractiveText::new(
                        ("links", order),
                        StyledText::new(text).with_highlights(hidden),
                    )
                    .on_click(ranges, move |place, window, cx| {
                        if let Some((_, link)) = links.get(place) {
                            links::click(link, confirm, window, cx);
                        }
                    })
                    .on_hover(move |place, _, _, _| {
                        let link = place.and_then(|place| {
                            let mut links = under.iter();
                            links.find(|(range, _)| range.contains(&place))
                        });
                        pointed.point(link.map(|(_, link)| Thing::Link(link.clone())));
                    })
                    .tooltip(move |place, window, cx| {
                        let (_, link) = hovered.iter().find(|(range, _)| range.contains(&place))?;
                        Some(Tooltip::new(links::shorten(&link.url)).build(window, cx))
                    }),
                ),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use barre_core::protocol::Settings;

    #[test]
    fn looks_and_links_cover_their_own_span() {
        let look = Look::new(
            crate::theme::palette(crate::theme::Mode::Light),
            &Settings::default(),
            1.0,
        );
        let link = Link {
            url: "https://example.com".into(),
            host: "example.com".into(),
            warning: None,
        };
        let spans = [
            Span::plain("Grüße "),
            Span {
                bold: true,
                ..Span::plain("fett")
            },
            Span::plain(""),
            Span {
                link: Some(link.clone()),
                ..Span::plain("🌿 hier")
            },
        ];
        let line = line(&spans, &look);
        assert_eq!(line.text, "Grüße fett🌿 hier");
        assert_eq!(line.links, [(12..21, link)]);
        assert_eq!(line.text.get(line.highlights[0].0.clone()), Some("fett"));
        assert_eq!(line.highlights.len(), 2);
    }
}
