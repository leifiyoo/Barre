use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, ElementId, Entity, FontWeight, IntoElement, ParentElement, Pixels, Rems,
    SharedString, Styled, div, px, relative, rems,
};
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_component::input::{Input, InputState};
use gpui_component::{Icon, Sizable};

use super::field_menu;
use crate::theme::{ActiveLook, IconName, fonts};

/// Every button is 32 high at normal text size.
const HEIGHT: Rems = rems(2.0);
/// A text field.
const FIELD: Rems = rems(44.0 / 16.0);
/// Round ends, whatever the height.
const ROUND: Pixels = px(999.0);
/// In fields and the button below them.
const LARGE: Rems = rems(15.0 / 16.0);
const TEXT: Rems = rems(14.0 / 16.0);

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
        .rounded(ROUND)
}

/// The one main action of a screen.
pub fn primary_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .primary()
        .label(label)
        .h(HEIGHT)
        .px_4()
        .rounded(ROUND)
        .text_size(TEXT)
}

/// The arrow beside a main action, with what else can be done: narrow, and only the
/// arrow. Even an empty label would push it off the middle.
pub fn arrow_button(id: impl Into<ElementId>, arrow: Icon, cx: &App) -> Button {
    Button::new(id)
        .primary()
        .icon(arrow.size(cx.look().size(12.0)))
        .h(HEIGHT)
        .w(cx.look().size(28.0))
        .px_0()
        .rounded(ROUND)
}

/// The main action below a field, as wide and as high as the field.
pub fn wide_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    primary_button(id, label).w_full().h(FIELD).text_size(LARGE)
}

/// An action that steps back behind the others: only its words.
pub fn quiet_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    plain_button(id, label).ghost()
}

/// An icon on a bar of glass. Pressed, it grows, so its background steps back.
pub fn bar_button(
    id: impl Into<ElementId>,
    icon: IconName,
    name: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let look = cx.look();
    let clear = look.canvas.opacity(0.0);
    let bare = ButtonCustomVariant::new(cx)
        .color(clear)
        .hover(look.ink.opacity(0.06))
        .active(clear)
        .foreground(look.ink);
    icon_button(id, icon, name).custom(bare)
}

/// Only its words, on a pane of glass that lights up itself. Another background on it
/// would look like a second button.
pub fn glass_button(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    let look = cx.look();
    let clear = look.canvas.opacity(0.0);
    let bare = ButtonCustomVariant::new(cx)
        .color(clear)
        .hover(clear)
        .active(clear)
        .foreground(look.ink);
    plain_button(id, label).custom(bare)
}

/// Filled, without an outline until it has the focus.
pub fn field(state: &Entity<InputState>, name: impl Into<SharedString>, cx: &App) -> Input {
    let look = cx.look();
    let input = Input::new(state)
        .context_menu(field_menu(state))
        .aria_label(name)
        // Round like the buttons below it, on the night.
        .when(look.night, |input| input.rounded_full());
    // `Input` has a method of the same name that is only for several lines.
    Styled::h(input, FIELD)
        .px_4()
        .text_size(LARGE)
        .border_color(look.edge())
        .bg(look.fill())
}

/// The title of a page, in the cut of the font for large text.
pub fn title(text: impl IntoElement, size: Pixels) -> Div {
    div()
        .font_family(fonts::DISPLAY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(size)
        .line_height(relative(1.2))
        .child(text)
}

/// Every other action with a word on it. Filled, never outlined.
pub fn plain_button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Button {
    Button::new(id)
        .small()
        .border_0()
        .label(label)
        .h(HEIGHT)
        .px_3p5()
        .rounded(ROUND)
        .text_size(TEXT)
}

/// An icon in a menu. By itself it would be smaller than its name and touch it.
pub fn menu_icon(icon: IconName) -> Icon {
    Icon::new(icon).size(px(16.0)).mr_1()
}
