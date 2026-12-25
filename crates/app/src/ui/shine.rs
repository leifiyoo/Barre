//! Words with a light that wanders over them, while something is being made.

use std::ops::Range;
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, ElementId, HighlightStyle, IntoElement, ParentElement,
    SharedString, StyledText, div,
};

use crate::theme::ActiveLook;

/// One way across, with a rest at the end.
const ROUND: Duration = Duration::from_millis(1700);
/// Half of the light, as a part of the words.
const WIDE: f32 = 0.35;
/// How much of the ink is there without the light.
const DARK: f32 = 0.38;

/// On the color of the frame. Only for what is on its way: it draws every frame. With reduced motion the words
/// stand still.
pub fn shine(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    cx: &App,
) -> impl IntoElement {
    let look = *cx.look();
    let text = text.into();
    div().with_animation(id, Animation::new(ROUND).repeat(), move |words, time| {
        let lit = lights(&text, time).map(|(place, light)| {
            let style = HighlightStyle {
                // Solid, because GPUI lays a clear color over the usual one.
                color: Some(
                    look.frame
                        .blend(look.ink.opacity(DARK + (1.0 - DARK) * light)),
                ),
                ..HighlightStyle::default()
            };
            (place, style)
        });
        words.child(StyledText::new(text.clone()).with_highlights(lit.collect::<Vec<_>>()))
    })
}

/// How bright each letter is, from 0 to 1.
fn lights(text: &str, time: f32) -> impl Iterator<Item = (Range<usize>, f32)> {
    let count = text.chars().count().max(1) as f32;
    // It comes from outside and leaves again, so the round has no seam.
    let center = -WIDE + (1.0 + 2.0 * WIDE) * time;
    text.char_indices()
        .enumerate()
        .map(move |(place, (at, c))| {
            let far = ((place as f32 + 0.5) / count - center).abs() / WIDE;
            let near = (1.0 - far).max(0.0);
            (at..at + c.len_utf8(), near * near * (3.0 - 2.0 * near))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_goes_from_the_first_letter_to_the_last() {
        let brightest = |time| {
            let all: Vec<_> = lights("Größe", time).collect();
            assert_eq!(all.last().map(|(place, _)| place.end), Some("Größe".len()));
            all.into_iter()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(place, _)| place.start)
        };
        assert!(lights("Größe", 0.0).all(|(_, light)| light < 0.01));
        assert_eq!(brightest(0.25), Some(0));
        assert_eq!(brightest(0.75), Some("Größ".len()));
        assert!(lights("Größe", 1.0).all(|(_, light)| light < 0.01));
    }
}
