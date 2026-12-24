use gpui::{ElementId, Rems, SharedString, Styled, rems};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable};

use crate::theme::IconName;

/// Every button is 28 high at normal text size.
const HEIGHT: Rems = rems(28.0 / 16.0);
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

/// Every other action with a word on it.
pub fn plain_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .small()
        .label(label)
        .h(HEIGHT)
        .px_2p5()
        .text_size(TEXT)
}
