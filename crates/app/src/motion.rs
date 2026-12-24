//! How things move. GPUI shows the last frame at once when motion is reduced,
//! so the change stays and the travel goes.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, App, ElementId, IntoElement, Pixels, Styled, Window,
    px,
};
use gpui_base::animation::cubic_bezier;
use gpui_base::motion::{Spring, spring};

/// Something new comes in: a pill, the composer.
pub const OPEN: Duration = Duration::from_millis(320);
pub const CLOSE: Duration = Duration::from_millis(180);
/// Other content in the same place.
pub const SWAP: Duration = Duration::from_millis(200);

/// A mark that follows a choice, such as the pill in the sidebar.
const FOLLOW: Spring = Spring::new(Duration::from_millis(280)).with_damping(0.86);
/// Large surfaces do not swing. They only slow down.
const SURFACE: Spring = Spring::new(Duration::from_millis(340)).with_epsilon(0.0005);

/// The place of a mark on its way to `target`. It can turn around at any time.
pub fn follow(id: impl Into<ElementId>, target: f32, window: &mut Window, cx: &mut App) -> f32 {
    spring(id.into(), target, FOLLOW, window, cx)
}

/// How far a surface has come in: 0 is away and 1 is there.
pub fn surface(id: impl Into<ElementId>, here: bool, window: &mut Window, cx: &mut App) -> f32 {
    let target = if here { 1.0 } else { 0.0 };
    spring(id.into(), target, SURFACE, window, cx).clamp(0.0, 1.0)
}

/// Between two sizes or places.
pub fn between(from: Pixels, to: Pixels, part: f32) -> Pixels {
    from + (to - from) * part
}

fn curve(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(cubic_bezier(0.22, 1.0, 0.36, 1.0))
}

/// For something that takes the place of what is there.
pub fn fade_in() -> Animation {
    curve(OPEN)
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

/// Other content that comes from the side the eye is on: it rises a little.
pub fn arrive<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
) -> AnimationElement<E> {
    element.with_animation(id, curve(SWAP), |element, part| {
        element
            .relative()
            .top(px(10.0 * (1.0 - part)))
            .opacity(part)
    })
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
