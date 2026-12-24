//! Small pieces that several screens use.

mod avatar;
mod bits;
mod host;
mod keyboard;

pub use avatar::avatar;
pub use bits::{
    field, icon_button, menu_icon, plain_button, primary_button, quiet_button, title, wide_button,
};
pub use host::short_host;
pub use keyboard::by_keyboard;
