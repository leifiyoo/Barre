use barre_core::protocol::Servers;
use barre_i18n::{key, t, tf};
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};
use gpui_component::input::InputState;
use gpui_component::{h_flex, v_flex};

use super::provider::{Typed, read_servers};
use crate::settings::picker;
use crate::theme::ActiveLook;
use crate::ui::field;

struct Server {
    host: Entity<InputState>,
    port: Entity<InputState>,
    start_tls: bool,
}

/// Server names set by hand.
pub struct ServerForm {
    servers: [Server; 2],
    /// Empty if it is the address.
    user: Entity<InputState>,
}

const NAMES: [&str; 2] = [key("Incoming"), key("Outgoing")];

impl ServerForm {
    /// Starts with the names most providers use.
    pub fn new(address: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let domain = address.rsplit('@').next().unwrap_or_default().trim();
        let mut server = |kind: &str, port: &str| Server {
            host: cx
                .new(|cx| InputState::new(window, cx).default_value(format!("{kind}.{domain}"))),
            port: cx.new(|cx| InputState::new(window, cx).default_value(port.to_owned())),
            start_tls: false,
        };
        Self {
            servers: [server("imap", "993"), server("smtp", "465")],
            user: cx.new(|cx| InputState::new(window, cx).placeholder(address.trim().to_owned())),
        }
    }

    pub fn read(&self, cx: &gpui::App) -> Result<Servers, String> {
        let texts = self
            .servers
            .each_ref()
            .map(|server| (server.host.read(cx).value(), server.port.read(cx).value()));
        let [imap, smtp] = std::array::from_fn(|place| Typed {
            host: &texts[place].0,
            port: &texts[place].1,
            start_tls: self.servers[place].start_tls,
        });
        read_servers(&imap, &smtp, &self.user.read(cx).value())
    }
}

impl Render for ServerForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let mut rows = Vec::new();
        for (place, name) in NAMES.into_iter().map(t).enumerate() {
            let this = cx.entity().downgrade();
            let server = &self.servers[place];
            let security = picker(
                tf("{name} security", &[("name", name)]),
                vec!["TLS".into(), "STARTTLS".into()],
                usize::from(server.start_tls),
                move |chosen, cx| {
                    // Fails only when the form is gone.
                    let _ = this.update(cx, |this, cx| {
                        this.servers[place].start_tls = chosen == 1;
                        cx.notify();
                    });
                },
            );
            rows.push(
                v_flex().w_full().gap_1().child(name).child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .child(div().flex_1().min_w_0().child(field(
                            &server.host,
                            tf("{name} server", &[("name", name)]),
                            cx,
                        )))
                        .child(div().w(look.size(80.0)).child(field(
                            &server.port,
                            tf("{name} port", &[("name", name)]),
                            cx,
                        )))
                        .child(div().w(look.size(112.0)).child(security)),
                ),
            );
        }
        rows.push(v_flex().w_full().gap_1().child(t("User name")).child(field(
            &self.user,
            t("User name"),
            cx,
        )));
        v_flex().w_full().gap_3().children(rows)
    }
}
