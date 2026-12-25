//! How things move. GPUI shows the last frame at once when motion is reduced,
//! so the change stays and the travel goes.

use std::time::Duration;

use gpui::{
    Animation, AnimationElement, AnimationExt, App, ElementId, IntoElement, ParentElement, Pixels,
    Styled, Window, div, px,
};
use gpui_base::animation::cubic_bezier;
use gpui_base::motion::{Spring, spring};

/// Something new comes in: a pill, the composer.
pub const OPEN: Duration = Duration::from_millis(200);
pub const CLOSE: Duration = Duration::from_millis(100);
/// Other content in the same place.
pub const SWAP: Duration = Duration::from_millis(120);

/// A mark that follows a choice, such as the pill in the sidebar.
const FOLLOW: Spring = Spring::new(Duration::from_millis(220)).with_damping(0.86);
/// Large surfaces do not swing. They only slow down.
const SURFACE: Spring = Spring::new(Duration::from_millis(240)).with_epsilon(0.0005);
/// What a press asks for and is waited on, such as the folders.
const QUICK: Spring = Spring::new(Duration::from_millis(150)).with_epsilon(0.001);

/// The place of a mark on its way to `target`. It can turn around at any time.
pub fn follow(id: impl Into<ElementId>, target: f32, window: &mut Window, cx: &mut App) -> f32 {
    spring(id.into(), target, FOLLOW, window, cx)
}

/// How far a surface has come in: 0 is away and 1 is there.
pub fn surface(id: impl Into<ElementId>, here: bool, window: &mut Window, cx: &mut App) -> f32 {
    let target = if here { 1.0 } else { 0.0 };
    spring(id.into(), target, SURFACE, window, cx).clamp(0.0, 1.0)
}

/// Like [`surface`], for a panel that a press opens.
pub fn panel(id: impl Into<ElementId>, here: bool, window: &mut Window, cx: &mut App) -> f32 {
    let target = if here { 1.0 } else { 0.0 };
    spring(id.into(), target, QUICK, window, cx).clamp(0.0, 1.0)
}

/// The size of an icon that was just chosen: it swells for a moment.
pub fn pop(id: impl Into<ElementId>, chosen: bool, window: &mut Window, cx: &mut App) -> f32 {
    let part = surface(id, chosen, window, cx);
    match chosen {
        true => 1.0 + 0.8 * part * (1.0 - part),
        false => 1.0,
    }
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

/// A picture may take its time, nobody waits for it.
pub fn scene_in() -> Animation {
    curve(OPEN * 2)
}

/// Unfolds downwards to `full`, about its height, then takes the height it needs.
/// Starts as high as the button it replaces, so nothing below jumps.
pub fn unfold<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    full: Pixels,
) -> AnimationElement<E> {
    // Slow at the start, so that the growing is seen.
    let grow = Animation::new(UNFOLD).with_easing(cubic_bezier(0.4, 0.0, 0.2, 1.0));
    let button = px(32.0);
    element.with_animation(id, grow, move |element, part| match part < 1.0 {
        true => element
            .max_h(button + (full - button) * part)
            .overflow_hidden()
            .opacity(part),
        false => element,
    })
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

/// From `distance` below to its place, or from above if that is negative.
pub fn glide<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    distance: Pixels,
) -> AnimationElement<E> {
    element.with_animation(id, curve(SWAP), move |element, part| {
        element.relative().top(distance * (1.0 - part))
    })
}

/// A form that unfolds below a button.
pub const UNFOLD: Duration = Duration::from_millis(280);

/// Between one row and the next.
const STEP: Duration = Duration::from_millis(6);

/// How long it takes until `count` rows are there.
pub fn in_turn_for(count: usize) -> Duration {
    STEP * u32::try_from(count).unwrap_or(0) + SWAP
}

/// One of several that come in one after the other.
pub fn in_turn<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
    place: usize,
) -> AnimationElement<E> {
    let all = in_turn_for(place);
    let wait = 1.0 - SWAP.as_secs_f32() / all.as_secs_f32();
    element.with_animation(id, Animation::new(all), move |element, time| {
        let part = after(wait, time);
        element
            .relative()
            .top(px(12.0 * (1.0 - part)))
            .opacity(part)
    })
}

/// A pill at the foot of the window, on its way in or out.
pub fn risen(element: impl IntoElement, part: f32) -> impl IntoElement {
    div()
        .relative()
        .top(px(12.0 * (1.0 - part)))
        .opacity(part)
        .child(element)
}

/// Shows only what takes longer than a moment.
pub fn later<E: Styled + IntoElement + 'static>(
    element: E,
    id: impl Into<ElementId>,
) -> AnimationElement<E> {
    element.with_animation(id, Animation::new(OPEN), |element, time| {
        element.opacity(after(0.5, time))
    })
}

/// Waits for a part of the time, and slows down at the end.
fn after(wait: f32, time: f32) -> f32 {
    let left = 1.0 - ((time - wait) / (1.0 - wait)).clamp(0.0, 1.0);
    1.0 - left * left * left
}

/// Keeps what is gone until it has left. Returns it with how far it is in. Has to
/// be called in every frame, also while there is nothing.
pub fn staying<T: Clone + 'static>(
    id: &'static str,
    now: Option<T>,
    window: &mut Window,
    cx: &mut App,
) -> Option<(T, f32)> {
    let part = surface((id, 0_usize), now.is_some(), window, cx);
    let last = window.use_keyed_state((id, 1_usize), cx, |_, _| None::<T>);
    if now.is_some() {
        last.update(cx, |last, _| last.clone_from(&now));
    } else if part <= 0.0 {
        last.update(cx, |last, _| *last = None);
    }
    let shown = now.or_else(|| last.read(cx).clone())?;
    (part > 0.0).then_some((shown, part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_ends_in_place() {
        assert_eq!(after(0.5, 0.0), 0.0);
        assert_eq!(after(0.5, 0.5), 0.0);
        assert_eq!(after(0.5, 1.0), 1.0);
        assert_eq!(after(0.0, 1.0), 1.0);
    }
}
