//! Asks about a server that the system does not trust, such as one at home.

use barre_core::protocol::PinnedCertificate;
use barre_i18n::{t, tf};
use gpui::{App, ParentElement, Styled, Window, div};
use gpui_component::button::ButtonVariant;
use gpui_component::{WindowExt, v_flex};

use crate::list::one_line;
use crate::settings::fingerprint;
use crate::theme::ActiveLook;

/// Cancel is the safe choice and has the focus.
pub fn ask(
    pin: PinnedCertificate,
    window: &mut Window,
    cx: &mut App,
    accept: impl Fn(PinnedCertificate, &mut App) + Clone + 'static,
) {
    window.open_alert_dialog(cx, move |dialog, _, cx| {
        let look = cx.look();
        let text = tf(
            "Nobody vouches for {host}. That is normal for a server of your own. Trust it only if its certificate has this fingerprint.",
            &[("host", &one_line(&pin.host))],
        );
        let (pin, accept) = (pin.clone(), accept.clone());
        dialog
            .confirm()
            .title(t("Trust this server?"))
            .description(
                v_flex().gap_3().text_size(look.text()).child(text).child(
                    div()
                        .text_size(look.text_small())
                        .text_color(look.ink_secondary)
                        .child(fingerprint(&pin.sha256)),
                ),
            )
            .ok_text(t("Trust it"))
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                accept(pin.clone(), cx);
                true
            })
    });
}
