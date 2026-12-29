use barre_core::mime::{Block, ImageRef, login_code};
use barre_core::protocol::{Command, Opened, RemoteImages};
use barre_i18n::{key, t, tf, translate};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, InteractiveElement, IntoElement, ParentElement,
    Role, SharedString, Stateful, StatefulInteractiveElement, Styled, div, px, rems,
};
use gpui_component::button::Button;
use gpui_component::{Icon, h_flex};
use jiff::tz::TimeZone;

use super::ReaderPane;
use super::elsewhere::replies_elsewhere;
use crate::list::long_date;
use crate::model::Design;
use crate::theme::{ActiveLook, IconName};
use crate::ui::plain_button;

const FORGED: &str = key("This message may not come from the address it shows.");
const FROM_FILE: &str = key("Opened from a file. The sender is not checked.");
const BLOCKED: &str = key("Loading images tells the sender that you read this.");
/// The rest of what it costs, on the button.
const ADDRESS: &str = key("The sender also sees your IP address");

/// What the reader should know about the sender. One warning at most: the
/// worst.
pub fn sender_warning(opened: &Opened) -> Option<&'static str> {
    if opened.message.headers.auth.failed() {
        Some(t(FORGED))
    } else if !opened.known_sender {
        Some(t("First message from this sender."))
    } else {
        None
    }
}

/// True if a picture of the message is on a server.
pub fn has_remote_images(blocks: &[Block]) -> bool {
    blocks.iter().any(|block| match block {
        Block::Image(ImageRef::Remote { .. }) => true,
        Block::Quote(inner) => has_remote_images(inner),
        Block::List { items, .. } => items.iter().any(|item| has_remote_images(item)),
        Block::Table(rows) => rows.iter().flatten().any(|cell| has_remote_images(cell)),
        _ => false,
    })
}

impl ReaderPane {
    /// Small chips above the body, side by side. Only what is a danger has a color.
    pub(super) fn banners(&self, opened: &Opened, cx: &mut Context<Self>) -> Option<AnyElement> {
        let look = *cx.look();
        let mut chips = Vec::new();
        // Anybody can write a file, so there is nothing to say about its sender.
        let warning = match self.shows_file(cx) {
            true => Some(t(FROM_FILE)),
            false => sender_warning(opened),
        };
        if let Some(warning) = warning {
            let chip = match warning == t(FORGED) {
                true => danger(IconName::Warning, warning, cx),
                false => chip(IconName::Info, warning, cx),
            };
            chips.push(chip.into_any_element());
        }
        let elsewhere = (!opened.draft)
            .then(|| replies_elsewhere(&opened.message.headers))
            .flatten();
        if let Some(address) = elsewhere {
            let text = tf(
                "Replies go to {address}, not to the sender.",
                &[("address", address)],
            );
            chips.push(danger(IconName::Warning, text, cx).into_any_element());
        }
        let code = (!opened.draft)
            .then(|| login_code(&opened.message.headers.subject, &opened.message.text))
            .flatten();
        if let Some(code) = code {
            let action = match self.copied {
                true => t("Copied"),
                false => t("Copy"),
            };
            let text = tf("Code {code}", &[("code", &code)]);
            let copy = small("copy-code", format!("{text} · {action}"))
                .icon(Icon::new(IconName::Copy))
                .debug_selector(|| "copy-code".into())
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                    this.copied = true;
                    cx.notify();
                }));
            let place = div().debug_selector(|| "login-code".into()).child(copy);
            chips.push(place.into_any_element());
        }
        let model = self.model.read(cx);
        let failed = model
            .open
            .and_then(|id| Some((id, model.failures.get(&id)?)));
        if let Some((id, reason)) = failed {
            let retry = small("retry", t("Retry")).on_click(cx.listener(move |this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.retry(id);
                    cx.notify();
                });
            }));
            let text = tf(
                "Not sent. {reason}",
                &[("reason", &translate(&crate::list::one_line(reason)))],
            );
            chips.push(
                danger(IconName::Warning, text, cx)
                    .child(retry)
                    .into_any_element(),
            );
        }
        let planned = model
            .open
            .and_then(|id| Some((id, *model.scheduled.get(&id)?)))
            .filter(|_| failed.is_none());
        if let Some((id, at)) = planned {
            let text = if at > jiff::Timestamp::now().as_second() {
                let at = long_date(at, &TimeZone::system());
                tf(
                    "Will be sent {at}. Barre has to be running then.",
                    &[("at", &at)],
                )
            } else {
                t("Waiting to be sent.").to_owned()
            };
            let button = |name: &'static str, label: &'static str, edit: bool| {
                small(name, label).on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |model, _| model.unschedule(id, edit));
                }))
            };
            chips.push(
                chip(IconName::Clock, text, cx)
                    .child(button("edit-scheduled", t("Edit"), true))
                    .child(button("cancel-scheduled", t("Cancel sending"), false))
                    .into_any_element(),
            );
        }
        if let Some(id) = model.unanswered() {
            let dismiss = small("dismiss-reminder", t("Dismiss")).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.model.update(cx, |model, cx| {
                        model.send(Command::DismissReminder(vec![id]));
                        cx.notify();
                    });
                },
            ));
            chips.push(
                chip(IconName::Clock, t("No answer yet."), cx)
                    .child(dismiss)
                    .into_any_element(),
            );
        }
        // Whoever never wants them does not need to hear of them each time.
        let never = model.settings.remote_images == RemoteImages::Never;
        let blocked = !opened.images_allowed && !model.images_wanted && !never;
        // Only the page knows the pictures behind its text.
        let incomplete = matches!(&model.design, Design::Drawn(sheet) if sheet.incomplete);
        if blocked && (incomplete || has_remote_images(&opened.message.body)) {
            // What it costs is said on the way to the click.
            let cost = format!("{} {}.", t(BLOCKED), t(ADDRESS));
            let load = small("load-images", t("Load images"))
                .icon(Icon::new(IconName::Image))
                .tooltip(cost.clone())
                .accessibility_label(tf("Load images. {address}.", &[("address", t(ADDRESS))]))
                .on_click(cx.listener(|this, _, _, cx| this.load_images(cx)));
            let place = div().debug_selector(|| "load-images".into()).child(load);
            chips.push(place.into_any_element());
        }
        let row = h_flex()
            .w_full()
            .flex_wrap()
            .gap_2()
            .text_size(look.text_small());
        (!chips.is_empty()).then(|| row.children(chips).into_any_element())
    }
}

/// A button of the size of a chip.
fn small(id: &'static str, label: impl Into<SharedString>) -> Button {
    plain_button(id, label).h(rems(1.75)).rounded_full()
}

/// What is good to know, with room for buttons.
fn chip(icon: IconName, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let ink = cx.look().ink_secondary;
    pill(icon, text.into(), cx).text_color(ink)
}

/// What can cost the reader something.
fn danger(icon: IconName, text: impl Into<SharedString>, cx: &App) -> Stateful<Div> {
    let red = cx.look().negative;
    pill(icon, text.into(), cx)
        .role(Role::Alert)
        .bg(red.opacity(0.1))
        .text_color(red)
}

fn pill(icon: IconName, text: SharedString, cx: &App) -> Stateful<Div> {
    let look = cx.look();
    h_flex()
        .id(text.clone())
        .role(Role::Status)
        .aria_label(text.clone())
        .min_h(rems(1.75))
        .max_w_full()
        .flex_wrap()
        .gap_1p5()
        .pl_2p5()
        .pr_2p5()
        .rounded(px(14.0))
        .bg(look.hover)
        .child(Icon::new(icon).size(look.size(14.0)).flex_none())
        .child(div().min_w_0().child(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use barre_core::mime::{AuthResults, Message, Verdict};

    fn opened(spf: Verdict, dkim: Verdict, dmarc: Verdict, known_sender: bool) -> Opened {
        let mut message = Message::default();
        message.headers.auth = AuthResults { spf, dkim, dmarc };
        Opened {
            account: barre_core::protocol::AccountId(1),
            message,
            designed: false,
            draft: false,
            known_sender,
            images_allowed: false,
        }
    }

    #[test]
    fn a_failed_check_beats_an_unknown_sender() {
        use Verdict::{Fail, Pass, Unknown};
        let warning = |spf, dkim, dmarc, known| {
            sender_warning(&opened(spf, dkim, dmarc, known)).unwrap_or_default()
        };
        assert!(warning(Pass, Pass, Fail, false).starts_with("This message"));
        assert!(warning(Fail, Fail, Unknown, true).starts_with("This message"));
        assert_eq!(warning(Fail, Pass, Pass, true), "");
        // Without a passed DKIM check nothing speaks for the sender any more.
        assert!(warning(Fail, Unknown, Unknown, true).starts_with("This message"));
        assert!(warning(Unknown, Fail, Unknown, true).starts_with("This message"));
        assert_eq!(warning(Fail, Pass, Unknown, true), "");
        assert_eq!(warning(Pass, Fail, Unknown, true), "");
        assert_eq!(warning(Unknown, Unknown, Unknown, true), "");
        assert!(warning(Pass, Pass, Pass, false).starts_with("First message"));
        assert_eq!(warning(Pass, Pass, Pass, true), "");
    }

    #[test]
    fn a_remote_image_is_found_at_any_depth() {
        let image = Block::Image(ImageRef::Remote {
            url: "https://example.com/a.png".into(),
            alt: String::new(),
        });
        let deep = Block::Quote(vec![Block::Table(vec![vec![vec![image]]])]);
        assert!(has_remote_images(&[Block::Rule, deep]));
        assert!(!has_remote_images(&[Block::Image(ImageRef::Inline {
            part: 1
        })]));
    }
}
