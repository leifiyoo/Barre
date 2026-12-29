//! Small pieces that several screens use.

pub(crate) mod aim;
mod avatar;
mod bits;
mod dropdown;
mod fade;
mod field_menu;
mod floating;
mod glide;
pub mod glow;
mod gradient;
pub mod grain;
mod host;
mod keyboard;
mod language;
mod lens;
pub mod moving;
mod pointer;
#[cfg(test)]
mod pointer_tests;
mod popup;
mod scene;
mod segments;
mod shine;
pub mod silk;
mod switch;
mod window_drag;

pub use avatar::{Faces, avatar};
pub use bits::{
    arrow_button, bar_button, field, glass_button, icon_button, menu_icon, plain_button,
    primary_button, quiet_button, title, wide_button,
};
pub use dropdown::{dropdown, menu_item, submenu_item};
pub use fade::Fade;
pub use field_menu::{area_menu, field_menu};
pub use floating::{floating, floating_bar, pressable};
pub use glide::{glide, gliding};
pub use host::short_host;
pub use keyboard::by_keyboard;
pub use language::{language_name, language_picker, spoken_name};
pub use pointer::{RightClick, close_menu, pointer_menu};
pub use scene::{Scene, scene};
pub use segments::{letters, segments};
pub use shine::shine;
pub use switch::switch;
pub use window_drag::drag_area;
