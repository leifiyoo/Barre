use gpui::{ElementId, SharedString, Styled, px};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable};

use crate::theme::IconName;

/// A round button with an icon only. `name` is its tooltip and what a screen
/// reader says.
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
        .rounded(px(999.0))
}

/// The one main action of a screen.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .primary()
        .label(label)
        .rounded(px(999.0))
        .px_4()
}

/// An action next to the main one.
pub fn pill_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .secondary()
        .small()
        .label(label)
        .rounded(px(999.0))
        .px_3()
}
