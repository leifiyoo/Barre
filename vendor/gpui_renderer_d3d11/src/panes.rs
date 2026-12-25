//! Finds the panes of glass among what GPUI wants drawn. Not part of the original crate.

use barre_glass::{Fill, Pane};
use gpui::{Quad, Shadow};

use super::moved;

/// A pane of glass.
pub(super) struct Glass {
    pub(super) pane: Pane,
    /// What may be drawn on: left, top, right, bottom.
    pub(super) clip: [f32; 4],
}

/// A quad that is not drawn as one.
pub(super) struct Stop {
    /// Its place among the quads of the scene.
    pub(super) at: usize,
    /// The pane to draw there. GPUI cuts a quad with round corners into its inside and
    /// the strips around it, which stand for nothing of their own.
    pub(super) glass: Option<Glass>,
}

/// The glass in a scene, from the lowest to the highest.
///
/// The parts of a cut quad may be apart, because GPUI sorts each by what is below it.
/// The inside has the most below it, so that is where the whole pane is drawn.
pub(super) fn find(quads: &[Quad]) -> Vec<Stop> {
    let mut stops: Vec<Stop> = Vec::new();
    // Each pane, and the stop of its inside.
    let mut found: Vec<(Glass, usize)> = Vec::new();
    for (at, quad) in quads.iter().enumerate() {
        // A mark has done its work and is not to be seen.
        if moved::mark(quad).is_some() {
            stops.push(Stop { at, glass: None });
            continue;
        }
        let Some(glass) = Glass::read(quad) else {
            continue;
        };
        let inside = glass.pane.radius == 0.0;
        let place = stops.len();
        stops.push(Stop { at, glass: None });
        let whole = found
            .iter_mut()
            .find(|(one, _)| one.pane.is_at(&glass.pane));
        match whole {
            Some((whole, stop)) => {
                whole.join(&glass);
                if inside {
                    *stop = place;
                }
            }
            None => found.push((glass, place)),
        }
    }
    for (mut glass, place) in found {
        glass.free();
        if let Some(stop) = stops.get_mut(place) {
            stop.glass = Some(glass);
        }
    }
    stops
}

/// Whether this shadow belongs to a pane. Glass has its own, and what lies below it
/// would shine through. A ring around what has the focus has a color and stays.
pub(super) fn has_own(stops: &[Stop], shadow: &Shadow) -> bool {
    let bounds = shadow.shape_bounds;
    let near = |one: f32, other: f32| (one - other).abs() < 0.5;
    shadow.color.s == 0.0
        && stops.iter().any(|stop| {
            stop.glass.as_ref().is_some_and(|glass| {
                let Pane { center, half, .. } = glass.pane;
                near(bounds.origin.x.0, center[0] - half[0])
                    && near(bounds.origin.y.0, center[1] - half[1])
                    && near(bounds.size.width.0, 2.0 * half[0])
                    && near(bounds.size.height.0, 2.0 * half[1])
            })
        })
}

impl Glass {
    fn read(quad: &Quad) -> Option<Self> {
        let color = quad.background.as_solid()?;
        let fill = Fill::read([color.h, color.s, color.l])?;
        let half = [
            quad.bounds.size.width.0 / 2.0,
            quad.bounds.size.height.0 / 2.0,
        ];
        let start = quad.bounds.origin;
        let mask = quad.content_mask.bounds;
        let end = mask.bottom_right();
        Some(Self {
            pane: Pane {
                fill,
                center: [start.x.0 + half[0], start.y.0 + half[1]],
                half,
                radius: quad.corner_radii.top_left.0.min(half[0]).min(half[1]),
                opacity: color.a,
            },
            clip: [mask.origin.x.0, mask.origin.y.0, end.x.0, end.y.0],
        })
    }

    /// Takes in another part of the same pane.
    fn join(&mut self, part: &Self) {
        self.pane.radius = self.pane.radius.max(part.pane.radius);
        for side in 0..4 {
            let (one, other) = (self.clip[side], part.clip[side]);
            self.clip[side] = if side < 2 {
                one.min(other)
            } else {
                one.max(other)
            };
        }
    }

    /// GPUI cuts what is around the shape with the strips, so an edge of theirs says
    /// nothing. The shadow goes on beyond it.
    fn free(&mut self) {
        let Pane { center, half, .. } = self.pane;
        for axis in 0..2 {
            if self.clip[axis] <= center[axis] - half[axis] + 0.5 {
                self.clip[axis] = f32::MIN;
            }
            if self.clip[axis + 2] >= center[axis] + half[axis] - 0.5 {
                self.clip[axis + 2] = f32::MAX;
            }
        }
    }
}
