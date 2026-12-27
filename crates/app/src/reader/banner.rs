use barre_core::mime::{Block, ImageRef, login_code};
use barre_core::protocol::{Command, Opened, RemoteImages};
use barre_i18n::{key, t, tf, translate};
use gpui::{
    AnyElement, ClipboardItem, Context, InteractiveElement, IntoElement, ParentElement, Styled,
    div, px,
};
use gpui_component::{Icon, h_flex};
use jiff::tz::TimeZone;

use super::ReaderPane;
use super::elsewhere::replies_elsewhere;
use crate::list::long_date;
use crate::model::Design;
use crate::states::notice;
use crate::theme::{ActiveLook, IconName};
use crate::ui::plain_button;

const FORGED: &str = key("This message may not come from the address it shows.");
const FROM_FILE: &str =
    key("Opened from a file. It is not in your mailbox, and nobody checked who sent it.");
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
    /// Quiet rows above the body.
    pub(super) fn banners(&self, opened: &Opened, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let look = *cx.look();
        let row = || {
            h_flex()
                .w_full()
                .min_h(look.size(36.0))
                // The button goes below the text where both do not fit.
                .flex_wrap()
                .pl_3()
                .pr_1p5()
                .py_1p5()
                .gap_2()
                .rounded(px(8.0))
                .bg(look.hover)
                .text_size(look.text())
        };
        let mut rows = Vec::new();
        // Anybody can write a file, so there is nothing to say about its sender.
        let warning = match self.shows_file(cx) {
            true => Some(t(FROM_FILE)),
            false => sender_warning(opened),
        };
        if let Some(warning) = warning {
            let serious = warning == t(FORGED);
            let color = if serious {
                look.negative
            } else {
                look.ink_secondary
            };
            let icon = if serious {
                IconName::Warning
            } else {
                IconName::Info
            };
            rows.push(
                row()
                    .child(
                        Icon::new(icon)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(color),
                    )
                    .child(div().flex_1().min_w_0().child(warning))
                    .into_any_element(),
            );
        }
        let elsewhere = (!opened.draft)
            .then(|| replies_elsewhere(&opened.message.headers))
            .flatten();
        if let Some(address) = elsewhere {
            let text = tf(
                "Replies go to {address}, not to the sender.",
                &[("address", address)],
            );
            rows.push(notice(text, cx).into_any_element());
        }
        let code = (!opened.draft)
            .then(|| login_code(&opened.message.headers.subject, &opened.message.text))
            .flatten();
        if let Some(code) = code {
            let label = match self.copied {
                true => t("Copied"),
                false => t("Copy"),
            };
            let text = tf("Code {code}", &[("code", &code)]);
            rows.push(
                row()
                    .debug_selector(|| "login-code".into())
                    .child(
                        Icon::new(IconName::Lock)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(look.ink_secondary),
                    )
                    .child(div().flex_1().min_w_0().child(text))
                    .child(
                        plain_button("copy-code", label)
                            .debug_selector(|| "copy-code".into())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(code.clone()));
                                this.copied = true;
                                cx.notify();
                            })),
                    )
                    .into_any_element(),
            );
        }
        let model = self.model.read(cx);
        let failed = model
            .open
            .and_then(|id| Some((id, model.failures.get(&id)?)));
        if let Some((id, reason)) = failed {
            let retry =
                plain_button("retry", t("Retry")).on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |model, cx| {
                        model.retry(id);
                        cx.notify();
                    });
                }));
            let text = tf(
                "Not sent. {reason}",
                &[("reason", &translate(&crate::list::one_line(reason)))],
            );
            rows.push(notice(text, cx).child(retry).into_any_element());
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
                plain_button(name, label).on_click(cx.listener(move |this, _, _, cx| {
                    this.model.update(cx, |model, _| model.unschedule(id, edit));
                }))
            };
            rows.push(
                row()
                    .child(
                        Icon::new(IconName::Clock)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(look.ink_secondary),
                    )
                    .child(div().flex_1().min_w(look.size(140.0)).child(text))
                    .child(button("edit-scheduled", t("Edit"), true))
                    .child(button("cancel-scheduled", t("Cancel sending"), false))
                    .into_any_element(),
            );
        }
        if let Some(id) = model.unanswered() {
            let dismiss = plain_button("dismiss-reminder", t("Dismiss")).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.model.update(cx, |model, cx| {
                        model.send(Command::DismissReminder(vec![id]));
                        cx.notify();
                    });
                },
            ));
            rows.push(
                notice(t("No answer yet."), cx)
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
            rows.push(
                row()
                    .debug_selector(|| "load-images".into())
                    .child(
                        Icon::new(IconName::Image)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(look.ink_secondary),
                    )
                    .child(div().flex_1().min_w(look.size(140.0)).child(t(BLOCKED)))
                    .child(
                        plain_button("load-images", t("Load images"))
                            .tooltip(t(ADDRESS))
                            .accessibility_label(tf(
                                "Load images. {address}.",
                                &[("address", t(ADDRESS))],
                            ))
                            .on_click(cx.listener(|this, _, _, cx| this.load_images(cx))),
                    )
                    .into_any_element(),
            );
        }
        rows
    }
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
