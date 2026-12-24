use gpui::{ElementId, Rems, SharedString, Styled, px, rems};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable};

use crate::theme::IconName;

/// Every button is 28 high at normal text size.
const HEIGHT: Rems = rems(28.0 / 16.0);
/// A text field.
const FIELD: Rems = rems(2.0);
const TEXT: Rems = rems(13.0 / 16.0);

/// A button with an icon only. `name` is its tooltip and what a screen reader
/// says.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    name: impl Into<SharedString>,
) -> Button {
    let name = name.into();
    Button::new(id)
        .ghost()
        .icon(Icon::new(icon))
        .accessibility_label(name.clone())
        .tooltip(name)
        .size(HEIGHT)
}

/// The one main action of a screen.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .primary()
        .label(label)
        .h(HEIGHT)
        .px_3()
        .text_size(TEXT)
}

/// The main action below a field, as wide and as high as the field.
pub fn wide_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    primary_button(id, label).w_full().h(FIELD)
}

/// Every other action with a word on it. Filled, never outlined.
pub fn plain_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .small()
        .border_0()
        .label(label)
        .h(HEIGHT)
        .px_2p5()
        .text_size(TEXT)
}

/// An icon in a menu. By itself it would be smaller than its name and touch it.
pub fn menu_icon(icon: IconName) -> Icon {
    Icon::new(icon).size(px(16.0)).mr_1()
}
