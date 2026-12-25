//! Small pieces that several screens use.

mod avatar;
mod bits;
mod dropdown;
mod floating;
mod glide;
mod gradient;
mod host;
mod keyboard;
mod lens;
pub mod moving;
mod scene;
mod segments;
mod shine;
mod switch;

pub use avatar::{Faces, avatar};
pub use bits::{
    bar_button, field, glass_button, icon_button, plain_button, primary_button, quiet_button,
    title, wide_button,
};
pub use dropdown::{dropdown, menu_item};
pub use floating::{floating, floating_bar, pressable};
pub use glide::{glide, gliding};
pub use host::short_host;
pub use keyboard::by_keyboard;
pub use scene::{Scene, scene};
pub use segments::segments;
pub use shine::shine;
pub use switch::switch;
