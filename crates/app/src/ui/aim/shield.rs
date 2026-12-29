//! Whether the pointer is on its way to a submenu.

use gpui::{Bounds, Pixels, Point, point, px};

/// How far past the corners of the submenu the line may point.
const SLACK: f32 = 24.0;

/// The shield between the pointer and the submenu, if `now` is on the way from `last`
/// to it.
pub(super) fn shield(
    last: Point<Pixels>,
    now: Point<Pixels>,
    submenu: Bounds<Pixels>,
) -> Option<Bounds<Pixels>> {
    let right = submenu.left() >= last.x;
    let near = if right {
        submenu.left()
    } else {
        submenu.right()
    };
    let towards = if right {
        now.x > last.x
    } else {
        now.x < last.x
    };
    if !towards || submenu.contains(&now) {
        return None;
    }
    let top = point(near, submenu.top() - px(SLACK));
    let bottom = point(near, submenu.bottom() + px(SLACK));
    let side = |a: Point<Pixels>, b: Point<Pixels>| {
        (now.x - b.x).as_f32() * (a.y - b.y).as_f32()
            - (a.x - b.x).as_f32() * (now.y - b.y).as_f32()
    };
    let sides = [side(last, top), side(top, bottom), side(bottom, last)];
    if sides.iter().any(|one| *one < 0.0) && sides.iter().any(|one| *one > 0.0) {
        return None;
    }
    let back = if right { -px(SLACK) } else { px(SLACK) };
    let from = point(now.x + back, now.y.min(submenu.top()) - px(SLACK));
    let to = point(near, now.y.max(submenu.bottom()) + px(SLACK));
    Some(Bounds::from_corners(
        point(from.x.min(to.x), from.y),
        point(from.x.max(to.x), to.y),
    ))
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, point, px, size};

    use super::shield;

    fn at(x: f32, y: f32) -> gpui::Point<gpui::Pixels> {
        point(px(x), px(y))
    }

    #[test]
    fn a_line_to_the_submenu_is_shielded_and_others_are_not() {
        let right = Bounds::new(at(200.0, 100.0), size(px(100.0), px(200.0)));
        // Down and to the right, towards the last entry.
        assert!(shield(at(100.0, 110.0), at(120.0, 135.0), right).is_some());
        // Straight down to the next line of the menu.
        assert!(shield(at(100.0, 110.0), at(101.0, 160.0), right).is_none());
        // Away from it.
        assert!(shield(at(100.0, 110.0), at(80.0, 110.0), right).is_none());
        // Arrived.
        assert!(shield(at(190.0, 150.0), at(220.0, 150.0), right).is_none());

        let left = Bounds::new(at(0.0, 100.0), size(px(100.0), px(200.0)));
        assert!(shield(at(200.0, 110.0), at(180.0, 135.0), left).is_some());
        assert!(shield(at(200.0, 110.0), at(220.0, 135.0), left).is_none());
    }
}
