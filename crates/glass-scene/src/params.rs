//! The numbers for the shader of one pane.

use barre_glass::{FIELDS, Fill, Matrix, Pane, tint_matrix, tone_matrix};

use crate::panes::Glass;

/// Enough for the softest blur of the largest pane.
pub const MOST_LEVELS: u32 = 8;
/// The texture grows in these steps, so that a pane that changes size rarely needs a
/// new one. All levels of it have whole sizes.
pub const STEP: u32 = 256;
/// The fields of the recipe, filled up to a whole register.
const RECIPE_FLOATS: usize = FIELDS.len().next_multiple_of(4);

/// The size of the texture for what is behind `area`, if the one of size `has` does not
/// do. It is never larger than the window rounded up.
pub fn room(has: [u32; 2], area: &Area, target: [u32; 2]) -> Option<[u32; 2]> {
    let most = target.map(|side| side.next_multiple_of(STEP));
    let fits = |axis: usize| has[axis] >= area.size[axis] && has[axis] <= most[axis];
    if fits(0) && fits(1) {
        return None;
    }
    Some([0, 1].map(|axis| {
        area.size[axis]
            .next_multiple_of(STEP)
            .max(has[axis].min(most[axis]))
    }))
}

/// The uniform block `Glass` of the shaders.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Params {
    pub drawn: [f32; 4],
    pub shape: [f32; 4],
    pub map: [f32; 4],
    pub filled: [f32; 4],
    pub face: Matrix,
    pub bleed: Matrix,
    pub tint: Matrix,
    pub target_size: [f32; 2],
    pub density: f32,
    pub radius: f32,
    pub tint_out: u32,
    pub source_level: f32,
    pub pad: [u32; 2],
    pub recipe: [f32; RECIPE_FLOATS],
}

/// The part of the target that a pane looks at.
pub struct Area {
    pub left: u32,
    pub top: u32,
    pub size: [u32; 2],
    pub levels: u32,
}

impl Area {
    pub fn of(pane: &Pane, target: [u32; 2]) -> Option<Self> {
        let recipe = pane.recipe();
        let softest = recipe.softest() * pane.fill.scale * 1.6;
        let levels = match softest > 0.0 {
            true => (softest.log2().ceil() as i32 + 1).clamp(2, MOST_LEVELS as i32) as u32,
            false => 1,
        };
        // On the grid of the softest level, what is behind moving glass keeps still.
        let grid = 1 << (levels - 1);
        let reach = recipe.reach() * pane.fill.scale;
        let side = |axis: usize| {
            let (center, half) = (pane.center[axis], pane.half[axis] + reach);
            // Casting ends at 0 and at the largest number.
            let from = ((center - half).floor() as u32) / grid * grid;
            let to = ((center + half).ceil() as u32)
                .min(target[axis])
                .next_multiple_of(grid)
                .min(target[axis]);
            (to > from).then(|| (from, to - from))
        };
        let ((left, wide), (top, high)) = (side(0)?, side(1)?);
        Some(Self {
            left,
            top,
            size: [wide, high],
            levels,
        })
    }
}

impl Params {
    pub fn new(glass: &Glass, area: &Area, texture: [u32; 2], target: [u32; 2]) -> Self {
        let Glass { pane, clip, .. } = glass;
        let Fill {
            scale, dark, tint, ..
        } = pane.fill;
        let recipe = pane.recipe();
        let [wide, high] = texture.map(|side| side as f32);
        let ([x, y], [half_wide, half_high]) = (pane.center, pane.half);
        // The shadow falls outside of the shape, but only where it falls on nothing
        // that is cut off.
        let out = recipe.outset() * scale;
        let [red, green, blue, _] = tint;
        let mut fields = [0.0; RECIPE_FLOATS];
        fields[..FIELDS.len()].copy_from_slice(&recipe.to_array());
        Self {
            drawn: [
                (x - half_wide - out).max(clip[0]),
                (y - half_high - out).max(clip[1]),
                (x + half_wide + out).min(clip[2]),
                (y + half_high + out).min(clip[3]),
            ],
            shape: [x, y, half_wide, half_high].map(|length| length / scale),
            map: [
                1.0 / wide,
                1.0 / high,
                -(area.left as f32) / wide,
                -(area.top as f32) / high,
            ],
            filled: [
                area.size[0] as f32 / wide,
                area.size[1] as f32 / high,
                1.0 / wide,
                1.0 / high,
            ],
            face: tone_matrix(
                recipe.face_white,
                recipe.face_black,
                recipe.face_saturation,
                recipe.face_veil,
            ),
            bleed: tone_matrix(
                recipe.bleed_white,
                recipe.bleed_black,
                recipe.bleed_saturation,
                0.0,
            ),
            tint: tint_matrix([red, green, blue], dark),
            target_size: target.map(|side| side as f32),
            density: scale,
            radius: pane.radius / scale,
            tint_out: u32::from(!dark),
            source_level: 0.0,
            pad: [0; 2],
            recipe: fields,
        }
    }

    /// For the pass that reads `level`, of which `size` is filled.
    pub fn blur(&mut self, level: u32, size: [u32; 2], texture: [u32; 2]) {
        let [wide, high] = texture.map(|side| (side >> level) as f32);
        let next = size.map(|side| side.div_ceil(2) as f32);
        self.map = [2.0 * next[0] / wide, 2.0 * next[1] / high, 0.0, 0.0];
        self.filled = [
            (size[0] as f32 - 0.5) / wide,
            (size[1] as f32 - 0.5) / high,
            1.0 / wide,
            1.0 / high,
        ];
    }
}
