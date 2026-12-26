use gpui::{BoxShadow, StatefulInteractiveElement, Styled, point, px};

use crate::theme::Look;

/// Lets `Tab` stop at a row that can be clicked. `Enter` then clicks it. The
/// ring only shows to people who use the keyboard.
pub fn by_keyboard<E: StatefulInteractiveElement + Styled>(row: E, look: &Look) -> E {
    let ring = BoxShadow {
        color: look.accent,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(2.0),
        // Outside, it would show through what has no fill of its own and hide the words.
        inset: true,
    };
    row.tab_index(0)
        .focus_visible(move |row| row.shadow(vec![ring]))
}
