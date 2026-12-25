//! Moves parts of the window as one piece. Not part of the original crate.
//!
//! The app paints a mark below and one above a part, see `Moved` in `crates/glass`. GPUI
//! gives everything that overlaps a rising number, so what is drawn within the marks and
//! has a number between theirs is the part. A frame without marks costs one look at the
//! quads.

use std::borrow::Cow;

use barre_glass::{End, Moved};
use gpui::{
    Bounds, ContentMask, Corners, Edges, MonochromeSprite, PolychromeSprite, Quad, ScaledPixels,
    Scene, Shadow, SubpixelSprite, TransformationMatrix, Underline, point, size,
};

/// What GPUI wants drawn, where it is drawn. Paths stay, because GPUI keeps theirs to
/// itself. Nothing that moves has one.
pub(super) struct Drawn<'a> {
    pub(super) shadows: Cow<'a, [Shadow]>,
    pub(super) quads: Cow<'a, [Quad]>,
    pub(super) underlines: Cow<'a, [Underline]>,
    pub(super) monochrome_sprites: Cow<'a, [MonochromeSprite]>,
    pub(super) subpixel_sprites: Cow<'a, [SubpixelSprite]>,
    pub(super) polychrome_sprites: Cow<'a, [PolychromeSprite]>,
}

/// The place in the order of drawing: the number, the kind of thing, and for quads their
/// place, because those of one number are drawn as they were painted.
type Place = (u32, u8, usize);

const BELOW_QUADS: u8 = 0;
const QUAD: u8 = 1;
const ABOVE_QUADS: u8 = 2;

struct Part {
    moved: Moved,
    bounds: Bounds<ScaledPixels>,
    first: Place,
    last: Place,
}

/// The mark that this quad is, if it is one.
pub(super) fn mark(quad: &Quad) -> Option<(End, Moved)> {
    let fill = quad.background.as_solid()?;
    let border = quad.border_color;
    Moved::read([[fill.h, fill.s, fill.l], [border.h, border.s, border.l]])
}

/// The parts, an inner one after the one around it.
fn parts(quads: &[Quad]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for (at, quad) in quads.iter().enumerate() {
        let Some((end, moved)) = mark(quad) else {
            continue;
        };
        let place = (quad.order, QUAD, at);
        match end {
            End::First => parts.push(Part {
                moved,
                bounds: quad.bounds,
                first: place,
                last: place,
            }),
            End::Last => {
                let open = |part: &&mut Part| part.last == part.first && part.bounds == quad.bounds;
                if let Some(part) = parts.iter_mut().rev().find(open) {
                    part.last = place;
                }
            }
        }
    }
    parts
}

fn moved_by(
    parts: &[Part],
    place: Place,
    bounds: &Bounds<ScaledPixels>,
    mask: &ContentMask<ScaledPixels>,
) -> Option<Moved> {
    let center = bounds.intersect(&mask.bounds).center();
    parts
        .iter()
        .rev()
        .filter(|part| {
            place > part.first && place < part.last && part.bounds.contains(&center)
        })
        .map(|part| part.moved)
        .reduce(Moved::then)
}

/// Moves each of `all` for which `place` finds a part.
fn each<'a, T: Clone>(
    all: &'a [T],
    find: impl Fn(usize, &T) -> Option<Moved>,
    change: impl Fn(&mut T, Moved),
) -> Cow<'a, [T]> {
    let mut all = Cow::Borrowed(all);
    for at in 0..all.len() {
        if let Some(moved) = find(at, &all[at]) {
            change(&mut all.to_mut()[at], moved);
        }
    }
    all
}

impl<'a> Drawn<'a> {
    pub(super) fn of(scene: &'a Scene) -> Self {
        let parts = parts(&scene.quads);
        let parts = parts.as_slice();
        macro_rules! moved {
            ($all:ident, $kind:expr, $change:expr) => {
                match parts.is_empty() {
                    true => Cow::Borrowed(scene.$all.as_slice()),
                    false => each(
                        &scene.$all,
                        |at, one| {
                            let place = (one.order, $kind, at);
                            moved_by(parts, place, &one.bounds, &one.content_mask)
                        },
                        $change,
                    ),
                }
            };
        }
        Self {
            shadows: moved!(shadows, BELOW_QUADS, |one, moved| {
                one.bounds = place(moved, one.bounds);
                one.shape_bounds = place(moved, one.shape_bounds);
                one.content_mask = clip(moved, &one.content_mask);
                one.blur_radius = one.blur_radius * smaller(moved);
                one.corner_radii = radii(moved, &one.corner_radii);
                one.shape_corner_radii = radii(moved, &one.shape_corner_radii);
            }),
            quads: moved!(quads, QUAD, |one, moved| {
                let half = |bounds: &Bounds<ScaledPixels>| {
                    bounds.size.width.min(bounds.size.height).0 / 2.0
                };
                // Round ends stay round, also when one side grows more than the other.
                let is_round = one.corner_radii.top_left.0 >= half(&one.bounds) - 0.5;
                one.bounds = place(moved, one.bounds);
                one.content_mask = clip(moved, &one.content_mask);
                one.corner_radii = match is_round {
                    true => Corners::all(ScaledPixels::from(half(&one.bounds))),
                    false => radii(moved, &one.corner_radii),
                };
                let widths = one.border_widths;
                one.border_widths = Edges {
                    top: widths.top * smaller(moved),
                    right: widths.right * smaller(moved),
                    bottom: widths.bottom * smaller(moved),
                    left: widths.left * smaller(moved),
                };
            }),
            underlines: moved!(underlines, ABOVE_QUADS, |one, moved| {
                one.bounds = place(moved, one.bounds);
                one.content_mask = clip(moved, &one.content_mask);
            }),
            monochrome_sprites: moved!(monochrome_sprites, ABOVE_QUADS, |one, moved| {
                one.transformation = matrix(moved).compose(one.transformation);
                one.content_mask = clip(moved, &one.content_mask);
            }),
            subpixel_sprites: moved!(subpixel_sprites, ABOVE_QUADS, |one, moved| {
                one.transformation = matrix(moved).compose(one.transformation);
                one.content_mask = clip(moved, &one.content_mask);
            }),
            polychrome_sprites: moved!(polychrome_sprites, ABOVE_QUADS, |one, moved| {
                one.bounds = place(moved, one.bounds);
                one.content_mask = clip(moved, &one.content_mask);
                one.corner_radii = radii(moved, &one.corner_radii);
            }),
        }
    }
}

fn smaller(moved: Moved) -> f32 {
    moved.scale[0].min(moved.scale[1])
}

fn radii(moved: Moved, radii: &Corners<ScaledPixels>) -> Corners<ScaledPixels> {
    let by = smaller(moved);
    Corners {
        top_left: radii.top_left * by,
        top_right: radii.top_right * by,
        bottom_right: radii.bottom_right * by,
        bottom_left: radii.bottom_left * by,
    }
}

fn place(moved: Moved, bounds: Bounds<ScaledPixels>) -> Bounds<ScaledPixels> {
    let (x, y) = (bounds.origin.x.0, bounds.origin.y.0);
    let (wide, high) = (bounds.size.width.0, bounds.size.height.0);
    Bounds {
        origin: point(
            ScaledPixels::from(moved.point(0, x)),
            ScaledPixels::from(moved.point(1, y)),
        ),
        size: size(
            ScaledPixels::from(wide * moved.scale[0]),
            ScaledPixels::from(high * moved.scale[1]),
        ),
    }
}

/// On whole pixels. GPUI cuts a quad into pieces that touch, and between two halves of a
/// pixel there would be a gap.
fn clip(moved: Moved, mask: &ContentMask<ScaledPixels>) -> ContentMask<ScaledPixels> {
    let bounds = place(moved, mask.bounds);
    let end = bounds.bottom_right();
    let whole = |at: ScaledPixels| ScaledPixels::from(at.0.round());
    ContentMask {
        bounds: Bounds::from_corners(
            point(whole(bounds.origin.x), whole(bounds.origin.y)),
            point(whole(end.x), whole(end.y)),
        ),
    }
}

fn matrix(moved: Moved) -> TransformationMatrix {
    let ([wide, high], translation) = (moved.scale, moved.shift);
    TransformationMatrix {
        rotation_scale: [[wide, 0.0], [0.0, high]],
        translation,
    }
}
