//! How glass travels from the app to the renderer.
//!
//! GPUI has no way to hand its renderer a new kind of thing to draw. A fill reaches it
//! unchanged, though, and a hue that no color has says that the rest of its numbers
//! describe glass. So glass goes wherever a color goes: into any element, and into the
//! theme of the component library.

use crate::Recipe;

/// What the glass is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    /// Frosted, for bars, menus and buttons.
    Regular,
    /// See-through, over pictures.
    Clear,
    /// Over the chosen part of a control, while it moves.
    Lens,
    /// The knob of a switch, while it moves.
    Knob,
}

const MATERIALS: [Material; 4] = [
    Material::Regular,
    Material::Clear,
    Material::Lens,
    Material::Knob,
];

/// A fill of glass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fill {
    pub material: Material,
    pub dark: bool,
    /// Pixels of the screen to a logical one.
    pub scale: f32,
    /// How far a lens or a knob has risen, from 0 to 1.
    pub lift: f32,
    /// How much it lights up under a finger, from 0 to 1.
    pub glow: f32,
    /// Red, green, blue and how much of them, from 0 to 1.
    pub tint: [f32; 4],
}

/// Hues run from 0 to 1. The scale is added to this.
const HUE: f32 = 1_000.0;
/// Larger ones do not exist.
const MOST_SCALE: f32 = 16.0;

/// A float holds whole numbers of 24 bits.
#[derive(Default)]
struct Bits {
    value: u32,
    used: u32,
}

impl Bits {
    fn put(mut self, part: u32, bits: u32) -> Self {
        self.value |= part << self.used;
        self.used += bits;
        debug_assert!(self.used <= 24, "a float has room for 24 bits");
        self
    }

    /// A share from 0 to 1.
    fn share(self, part: f32, bits: u32) -> Self {
        let most = ((1_u32 << bits) - 1) as f32;
        self.put((part.clamp(0.0, 1.0) * most).round() as u32, bits)
    }

    fn take(&mut self, bits: u32) -> u32 {
        let part = self.value & ((1 << bits) - 1);
        self.value >>= bits;
        part
    }

    fn take_share(&mut self, bits: u32) -> f32 {
        let most = ((1_u32 << bits) - 1) as f32;
        self.take(bits) as f32 / most
    }

    fn of(value: f32) -> Self {
        Self {
            value: value as u32,
            used: 0,
        }
    }

    fn float(&self) -> f32 {
        self.value as f32
    }
}

impl Fill {
    /// Hue, saturation and lightness of the color that stands for it. Its opacity is
    /// that of the glass.
    pub fn mark(&self) -> [f32; 3] {
        let [red, green, blue, amount] = self.tint;
        let color = Bits::default().share(red, 8).share(green, 8).share(blue, 8);
        let rest = Bits::default()
            .put(self.material as u32, 2)
            .put(u32::from(self.dark), 1)
            .share(self.lift, 8)
            .share(self.glow, 6)
            .share(amount, 7);
        [HUE + self.scale, rest.float(), color.float()]
    }

    /// `None` for a color that is one.
    pub fn read([hue, rest, color]: [f32; 3]) -> Option<Self> {
        let scale = hue - HUE;
        if !(0.1..=MOST_SCALE).contains(&scale) {
            return None;
        }
        let (mut color, mut rest) = (Bits::of(color), Bits::of(rest));
        let material = MATERIALS.get(rest.take(2) as usize).copied()?;
        let dark = rest.take(1) == 1;
        let (lift, glow) = (rest.take_share(8), rest.take_share(6));
        let [red, green, blue] = [(); 3].map(|()| color.take_share(8));
        Some(Self {
            material,
            dark,
            scale,
            lift,
            glow,
            tint: [red, green, blue, rest.take_share(7)],
        })
    }
}

/// One piece of glass. Lengths are in pixels of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pane {
    pub fill: Fill,
    pub center: [f32; 2],
    /// Half of its width and height.
    pub half: [f32; 2],
    pub radius: f32,
    pub opacity: f32,
}

impl Pane {
    /// Whether both are the same shape in the same place, but for the corners.
    pub fn is_at(&self, other: &Self) -> bool {
        self.fill == other.fill && self.center == other.center && self.half == other.half
    }

    /// The inputs of the shader. Most depend on the shorter side.
    pub fn recipe(&self) -> Recipe {
        let Fill {
            material,
            dark,
            scale,
            lift,
            glow,
            tint: [.., amount],
        } = self.fill;
        let [wide, high] = self.half;
        let side = 2.0 * wide.min(high) / scale;
        Recipe {
            tint_amount: amount,
            glow,
            glow_fill: glow,
            glow_radius: (wide.max(high) / scale).max(1.0),
            opacity: self.opacity,
            ..Recipe::new(material, side, dark, scale, lift)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(material: Material) -> Fill {
        Fill {
            material,
            dark: true,
            scale: 1.5,
            lift: 1.0,
            glow: 0.0,
            tint: [0.0, 1.0, 0.2, 1.0],
        }
    }

    #[test]
    fn a_fill_comes_out_as_it_went_in() {
        for material in MATERIALS {
            assert_eq!(Fill::read(fill(material).mark()), Some(fill(material)));
        }
    }

    #[test]
    fn a_color_is_no_glass() {
        for hue in [0.0, 0.5, 1.0, 360.0, f32::NAN] {
            assert_eq!(Fill::read([hue, 1.0, 0.5]), None);
        }
    }

    #[test]
    fn the_size_of_a_pane_counts_in_logical_pixels() {
        let pane = Pane {
            fill: fill(Material::Regular),
            center: [812.5, 40.0],
            half: [120.0, 18.0],
            radius: 18.0,
            opacity: 0.5,
        };
        assert_eq!(pane.recipe().inner_amount, -12.0);
        assert_eq!(pane.recipe().opacity, 0.5);
    }
}
