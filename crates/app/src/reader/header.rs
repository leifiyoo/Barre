use barre_core::mime::{Address, Link, Unsubscribe};
use barre_core::protocol::{Command, Opened};
use gpui::prelude::FluentBuilder;
use gpui::{
    Anchor, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::{Icon, Sizable, h_flex, v_flex};
use jiff::tz::TimeZone;

use super::{ReaderPane, click_link};
use crate::keys;
use crate::layout::{Panes, panes_for};
use crate::list::{long_date, now, one_line, short_date};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{avatar, icon_button, short_host};

/// The names of `people`, at most five of them.
fn names(people: &[Address]) -> String {
    let mut names: Vec<_> = people
        .iter()
        .take(5)
        .map(|person| one_line(person.label()))
        .collect();
    if people.len() > 5 {
        names.push(format!("{} more", people.len() - 5));
    }
    names.join(", ")
}

/// The page of a mailing list as a link. It was checked when the mail was read.
fn page(url: &str) -> Link {
    let host = url.split("://").nth(1).unwrap_or(url);
    Link {
        url: url.into(),
        host: host.split(['/', '?', '#']).next().unwrap_or(host).into(),
        warning: None,
    }
}

impl ReaderPane {
    /// Buttons above the message. They stay while it scrolls.
    pub(super) fn toolbar(
        &self,
        opened: &Opened,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let alone = panes_for(window.viewport_size().width.as_f32()) == Panes::One;
        h_flex()
            .h(look.size(52.0))
            .flex_none()
            .px_4()
            .gap_1()
            .when(alone, |bar| {
                bar.child(
                    icon_button("back", IconName::Back, "Back to the list")
                        .small()
                        .on_click(|_, window, cx| {
                            window.dispatch_action(Box::new(keys::Close), cx)
                        }),
                )
            })
            .child(div().flex_1())
            .child(
                icon_button("archive", IconName::Archive, "Archive")
                    .small()
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Archive), cx)),
            )
            .child(
                icon_button("delete", IconName::Trash, "Delete")
                    .small()
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Delete), cx)),
            )
            .child(
                icon_button("reply-top", IconName::Reply, "Reply")
                    .small()
                    .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Reply), cx)),
            )
            .child(self.more(opened, cx))
    }

    fn more(&self, opened: &Opened, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.read(cx);
        let open = model.open;
        let row = model.open_line();
        let flagged = row.is_some_and(|row| row.flagged);
        let unread = row.is_some_and(|row| row.unread);
        let list = opened.message.headers.unsubscribe.clone();
        let sender = opened
            .message
            .headers
            .from
            .first()
            .map(|from| from.email.clone());
        let known = opened.known_sender;
        let model = self.model.clone();
        icon_button("more", IconName::More, "More")
            .small()
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                let send = |command: Command| {
                    let model = model.clone();
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                        model.read(cx).send(command.clone());
                    }
                };
                let mut menu = menu
                    .menu_with_icon(
                        "Reply all",
                        Icon::new(IconName::ReplyAll),
                        Box::new(keys::ReplyAll),
                    )
                    .menu_with_icon(
                        "Forward",
                        Icon::new(IconName::Forward),
                        Box::new(keys::Forward),
                    )
                    .separator()
                    .menu_with_icon(
                        if flagged { "Remove flag" } else { "Flag" },
                        Icon::new(IconName::Flag),
                        Box::new(keys::ToggleFlag),
                    )
                    .menu_with_icon(
                        if unread {
                            "Mark as read"
                        } else {
                            "Mark as unread"
                        },
                        Icon::new(IconName::Mail),
                        Box::new(keys::ToggleRead),
                    )
                    .menu_with_icon("Spam", Icon::new(IconName::Spam), Box::new(keys::Spam))
                    .separator();
                if let (Some(id), Some(list)) = (open, &list) {
                    let label = match list {
                        Unsubscribe::Page(_) => "Unsubscribe on the web",
                        _ => "Unsubscribe",
                    };
                    let item = PopupMenuItem::new(label);
                    menu = menu.item(match list {
                        Unsubscribe::Page(url) => {
                            let (model, link) = (model.clone(), page(url));
                            item.on_click(move |_, window, cx| {
                                let setting = model.read(cx).settings.confirm_links;
                                click_link(&link, setting, window, cx);
                            })
                        }
                        _ => item.on_click(send(Command::Unsubscribe(id))),
                    });
                }
                if let Some(sender) = sender.clone() {
                    if !known {
                        menu = menu.item(
                            PopupMenuItem::new("Trust sender")
                                .on_click(send(Command::Trust(sender.clone()))),
                        );
                    }
                    menu = menu.item(
                        PopupMenuItem::new("Block sender")
                            .danger()
                            .on_click(send(Command::Block(sender))),
                    );
                }
                menu
            })
    }

    pub(super) fn subject(&self, opened: &Opened, cx: &Context<Self>) -> impl IntoElement + use<> {
        let look = cx.look();
        let subject = match opened.message.headers.subject.trim() {
            "" => "(No subject)".into(),
            subject => one_line(subject),
        };
        div()
            .id("subject")
            .role(Role::Heading)
            .aria_level(1)
            .aria_label(subject.clone())
            .w_full()
            .line_clamp(3)
            .text_size(look.text_title())
            .line_height(look.size(26.0))
            .font_weight(FontWeight::SEMIBOLD)
            .child(subject)
    }

    /// Sender and date.
    pub(super) fn header(
        &self,
        opened: &Opened,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let headers = &opened.message.headers;
        let from = headers.from.first().cloned().unwrap_or_default();
        let date = headers
            .date
            .map(|date| {
                // The address needs the room more than the date does.
                let narrow = panes_for(window.viewport_size().width.as_f32()) == Panes::One;
                if narrow {
                    short_date(date, now(), &TimeZone::system())
                } else {
                    long_date(date, &TimeZone::system())
                }
            })
            .unwrap_or_default();
        let quiet = || {
            div()
                .truncate()
                .text_size(look.text())
                .text_color(look.ink_secondary)
        };
        let (before, domain) = match from.email.rsplit_once('@') {
            Some((before, domain)) => (before, format!("@{}", short_host(domain))),
            None => (from.email.as_str(), String::new()),
        };
        // Always with the address: the name alone can say anything.
        let who = h_flex()
            .w_full()
            .min_w_0()
            .gap_2()
            .when(from.name.is_some(), |who| {
                who.child(
                    div()
                        .min_w_0()
                        .max_w_1_2()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(one_line(from.label())),
                )
            })
            .child(
                // A long first part may be cut, the domain may not.
                h_flex()
                    .min_w_0()
                    .text_color(look.ink_secondary)
                    .child(div().min_w_0().truncate().child(one_line(before)))
                    .child(div().flex_none().child(domain)),
            );
        let to = names(&[headers.to.as_slice(), headers.cc.as_slice()].concat());
        h_flex()
            .w_full()
            .gap_3()
            .child(avatar(&from.email, look.size(36.0), cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .text_size(look.size(14.0))
                    .child(who)
                    .child(quiet().child(format!("To {to}"))),
            )
            .child(quiet().flex_none().child(date))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_recipients_are_counted() {
        let people = |count: usize| -> Vec<Address> {
            (0..count)
                .map(|number| Address {
                    name: None,
                    email: format!("{number}@example.com"),
                })
                .collect()
        };
        assert_eq!(names(&people(2)), "0@example.com, 1@example.com");
        assert!(names(&people(900)).ends_with("4@example.com, 895 more"));
        assert_eq!(names(&[]), "");
    }
}
