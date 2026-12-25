//! Moves a part of the window as one piece: the pane and everything that is on it.
//!
//! GPUI can only place elements. It cannot scale one with its words and icons. So the
//! app paints a mark before and after the part, and the renderer moves what lies
//! between them. Like glass, a mark is a color that does not exist.

use crate::flex::Bend;

/// Where the points of a part go, in pixels of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub scale: [f32; 2],
    pub shift: [f32; 2],
}

/// Which end of the part a mark stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    First,
    Last,
}

const FIRST: f32 = 2_000.0;
const LAST: f32 = 2_001.0;

impl Moved {
    pub const NONE: Self = Self {
        scale: [1.0; 2],
        shift: [0.0; 2],
    };

    /// Bends around a point that stays where it is. Lengths are in logical pixels, of
    /// which each is `density` pixels of the screen.
    pub fn around(point: [f32; 2], bend: Bend, density: f32) -> Self {
        let shift =
            |axis: usize| (point[axis] * (1.0 - bend.scale[axis]) + bend.shift[axis]) * density;
        Self {
            scale: bend.scale,
            shift: [shift(0), shift(1)],
        }
    }

    pub fn point(&self, axis: usize, at: f32) -> f32 {
        self.scale[axis] * at + self.shift[axis]
    }

    /// First this one, then `next`.
    pub fn then(self, next: Self) -> Self {
        Self {
            scale: [0, 1].map(|axis| next.scale[axis] * self.scale[axis]),
            shift: [0, 1].map(|axis| next.point(axis, self.shift[axis])),
        }
    }

    /// Hue, saturation and lightness of the fill and of the border that stand for it.
    pub fn mark(&self, end: End) -> [[f32; 3]; 2] {
        let hue = match end {
            End::First => FIRST,
            End::Last => LAST,
        };
        let ([wide, high], [x, y]) = (self.scale, self.shift);
        [[hue, wide, high], [x, y, 0.0]]
    }

    /// `None` for a color that is one.
    pub fn read([fill, border]: [[f32; 3]; 2]) -> Option<(End, Self)> {
        let [hue, wide, high] = fill;
        let end = match hue {
            FIRST => End::First,
            LAST => End::Last,
            _ => return None,
        };
        let [x, y, _] = border;
        Some((
            end,
            Self {
                scale: [wide, high],
                shift: [x, y],
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_comes_out_as_it_went_in() {
        let moved = Moved {
            scale: [1.1, 0.9],
            shift: [-12.5, 3.0],
        };
        for end in [End::First, End::Last] {
            assert_eq!(Moved::read(moved.mark(end)), Some((end, moved)));
        }
        assert_eq!(Moved::read([[0.5, 1.0, 1.0], [0.0; 3]]), None);
    }

    #[test]
    fn the_point_in_the_middle_only_shifts() {
        let bend = Bend {
            scale: [2.0, 0.5],
            shift: [3.0, 0.0],
        };
        let moved = Moved::around([10.0, 20.0], bend, 1.5);
        assert_eq!(moved.point(0, 15.0), 19.5);
        assert_eq!(moved.point(1, 30.0), 30.0);
    }

    #[test]
    fn a_part_in_a_part_moves_with_both() {
        let one = Moved {
            scale: [2.0; 2],
            shift: [1.0; 2],
        };
        let both = one.then(Moved {
            scale: [3.0; 2],
            shift: [5.0; 2],
        });
        assert_eq!(both.point(0, 4.0), 3.0 * (2.0 * 4.0 + 1.0) + 5.0);
    }
}
