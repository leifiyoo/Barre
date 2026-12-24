use barre_core::protocol::Servers;
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};
use gpui_component::input::{Input, InputState};
use gpui_component::{h_flex, v_flex};

use super::provider::{Typed, read_servers};
use crate::settings::picker;
use crate::theme::ActiveLook;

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

const NAMES: [&str; 2] = ["Incoming", "Outgoing"];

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
        for (place, name) in NAMES.into_iter().enumerate() {
            let this = cx.entity().downgrade();
            let server = &self.servers[place];
            let security = picker(
                format!("{name} security"),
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
                        .child(
                            div().flex_1().min_w_0().child(
                                Input::new(&server.host).aria_label(format!("{name} server")),
                            ),
                        )
                        .child(
                            div()
                                .w(look.size(72.0))
                                .child(Input::new(&server.port).aria_label(format!("{name} port"))),
                        )
                        .child(div().w(look.size(104.0)).child(security)),
                ),
            );
        }
        rows.push(
            v_flex()
                .w_full()
                .gap_1()
                .child("User name")
                .child(Input::new(&self.user).aria_label("User name")),
        );
        v_flex().w_full().gap_3().children(rows)
    }
}
