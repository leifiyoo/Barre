//! Liquid Glass: how a pane bends, blurs and tones what is behind it.
//!
//! A port of the optics of Glass-HQ/liquid-glass (MIT, see `LICENSE-GLASS-HQ`), which
//! follow QuartzCore as documented by ktiays in IPR (MIT, see `LICENSE-IPR`). The app
//! paints an element with a [`Fill`]. The renderer finds it there and turns it into a
//! [`Recipe`] for its shader.

mod color;
mod flex;
mod lens;
mod mark;
mod moved;
mod recipe;
mod spring;

pub use color::{Matrix, tint_matrix, tone_matrix};
pub use flex::{Bend, Flex, MOUSE};
pub use lens::{Lens, Shape};
pub use mark::{Fill, Material, Pane};
pub use moved::{End, Moved};
pub use recipe::{FIELDS, Recipe};
pub use spring::{Spring, band};
