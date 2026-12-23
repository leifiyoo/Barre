//! How things move. GPUI shows the last frame at once when motion is reduced,
//! so the change stays and the travel goes.

use std::time::Duration;

use gpui::{Animation, AnimationElement, AnimationExt, ElementId, IntoElement, Pixels, Styled, px};
use gpui_base::animation::cubic_bezier;

/// Something new comes in: a pill, the composer.
pub const OPEN: Duration = Duration::from_millis(320);
pub const CLOSE: Duration = Duration::from_millis(180);
/// Other content in the same place.
pub const SWAP: Duration = Duration::from_millis(200);

fn curve(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(cubic_bezier(0.22, 1.0, 0.36, 1.0))
}

/// Fades in and rises a little. `id` has to change for it to run again.
pub fn open<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
) -> AnimationElement<E> {
    element.with_animation(id, curve(OPEN), |element, part| {
        element.relative().top(px(8.0 * (1.0 - part))).opacity(part)
    })
}

pub fn close<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
) -> AnimationElement<E> {
    element.with_animation(id, curve(CLOSE), |element, part| {
        element.opacity(1.0 - part)
    })
}

pub fn swap<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
) -> AnimationElement<E> {
    element.with_animation(id, curve(SWAP), |element, part| element.opacity(part))
}

/// Moves up from `distance` below to its place.
pub fn glide<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    distance: Pixels,
) -> AnimationElement<E> {
    element.with_animation(id, curve(SWAP), move |element, part| {
        element.relative().top(distance * (1.0 - part))
    })
}
