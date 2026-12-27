use barre_i18n::{t, tf};
use std::rc::Rc;

use barre_core::mime::Address;
use barre_core::protocol::{Command, Opened};
use gpui::prelude::FluentBuilder;
use gpui::{
    Anchor, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, px, rems,
};
use gpui_component::{h_flex, v_flex};
use jiff::tz::TimeZone;

use super::ReaderPane;
use super::conversation::topic;
use super::head_text::{WHOLE, details, everyone, selectable};
use super::leaving::leave_list;
use super::menu::{Thing, filter_from, mail_from};
use super::muting::mute_item;
use crate::composer::same;
use crate::keys;
use crate::layout::{BAR, Panes, panes, reader_is_wide};
use crate::list::{long_date, now, one_line, short_date};
use crate::model::Design;
use crate::moving;
use crate::snooze;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{
    avatar, bar_button, drag_area, dropdown, floating, floating_bar, menu_item, pressable,
    short_host, title,
};

/// The names of `people`, at most five of them.
fn names(people: &[Address]) -> String {
    let mut names: Vec<_> = people
        .iter()
        .take(5)
        .map(|person| one_line(person.label()))
        .collect();
    if people.len() > 5 {
        names.push(tf("{n} more", &[("n", &(people.len() - 5).to_string())]));
    }
    names.join(", ")
}

impl ReaderPane {
    /// The open mail comes from a file and is in no mailbox.
    pub(super) fn shows_file(&self, cx: &Context<Self>) -> bool {
        self.model.read(cx).open.is_some_and(|id| id.is_file())
    }

    /// What people do with most mail. The rest is in the menu. The line stays while the
    /// message scrolls.
    pub(super) fn toolbar(
        &self,
        opened: &Opened,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let alone = panes(window, cx) == Panes::One;
        let kept = !self.shows_file(cx);
        let flagged = self
            .model
            .read(cx)
            .open_line()
            .is_some_and(|row| row.flagged);
        let muted = self.model.read(cx).open_line().is_some_and(|row| row.muted);
        let model = self.model.clone();
        let summarize = self.summarize_button(cx);
        let more = pressable("more-press", self.more(opened, cx));
        let cx = &*cx;
        let button = |id, icon, name, action: fn() -> Box<dyn gpui::Action>| {
            bar_button(id, icon, name, cx)
                .on_click(move |_, window, cx| window.dispatch_action(action(), cx))
        };
        let press =
            |id, icon, name, action| pressable((id, 0_usize), button(id, icon, name, action));
        let room = || div().w(px(4.0));
        let back = alone.then(|| {
            let back = button("back", IconName::Back, t("Back to the list"), || {
                Box::new(keys::Close)
            });
            floating("back-glass").child(back.size(rems(2.5)))
        });
        let actions = floating_bar("actions")
            .h(look.size(40.0))
            .child(room())
            .children(summarize)
            .children(self.reply_button(opened, cx))
            // Only a flag that is set is worth a place.
            .when(kept && flagged, |bar| {
                bar.child(press("flag", IconName::FlagFill, t("Unpin"), || {
                    Box::new(keys::ToggleFlag)
                }))
            })
            // The same goes for a muted conversation.
            .when(kept && muted, |bar| {
                let button = bar_button("unmute", IconName::BellOff, t("Unmute conversation"), cx)
                    .on_click(move |_, _, cx| {
                        model.update(cx, |model, cx| {
                            model.mute(false);
                            cx.notify();
                        });
                    });
                bar.child(pressable(("unmute", 0_usize), button))
            })
            .when(kept, |bar| {
                bar.child(press("archive", IconName::Archive, t("Archive"), || {
                    Box::new(keys::Archive)
                }))
                .child(press("delete", IconName::Trash, t("Delete"), || {
                    Box::new(keys::Delete)
                }))
            })
            .child(more)
            .child(room());
        h_flex()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(look.size(BAR))
            .px_3()
            .children(back)
            .child(drag_area("reader-top").flex_1().h_full())
            .child(actions)
    }

    fn more(&self, opened: &Opened, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let model = self.model.read(cx);
        let open = model.open;
        let row = model.open_line();
        let unread = row.is_some_and(|row| row.unread);
        let flagged = row.is_some_and(|row| row.flagged);
        let muted = row.is_some_and(|row| row.muted);
        let list = opened.message.headers.unsubscribe.clone();
        let sender = opened
            .message
            .headers
            .from
            .first()
            .map(|from| from.email.clone());
        // Whoever wrote before is known, but only the user can trust them.
        let trusted = sender.as_ref().is_some_and(|sender| {
            let all = &model.settings.trusted_senders;
            all.iter().any(|one| one.eq_ignore_ascii_case(sender))
        });
        let kept = !self.shows_file(cx);
        let own = model.own_addresses();
        let from = &opened.message.headers.from;
        let sent = !opened.draft
            && from
                .iter()
                .any(|one| own.iter().any(|mine| same(mine, one)));
        let as_text = model.as_text;
        let designed = !matches!(model.design, Design::None);
        let spam = model.in_spam();
        let model = self.model.clone();
        let this = cx.entity().downgrade();
        dropdown(
            "more",
            bar_button("more", IconName::More, t("More"), cx),
            Anchor::TopRight,
            move |menu, window, cx| {
                let send = |command: Command| {
                    let model = model.clone();
                    move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                        model.read(cx).send(command.clone());
                    }
                };
                let mut menu = menu
                    .item(
                        menu_item(t("Reply all"), Some(IconName::ReplyAll))
                            .action(Box::new(keys::ReplyAll)),
                    )
                    .item(
                        menu_item(t("Forward"), Some(IconName::Forward))
                            .action(Box::new(keys::Forward)),
                    )
                    .item(
                        menu_item(t("Print or save as PDF…"), Some(IconName::File))
                            .action(Box::new(keys::Print)),
                    );
                if sent && kept {
                    menu = menu.item(
                        menu_item(t("Edit as new mail"), Some(IconName::Write))
                            .action(Box::new(keys::WriteAgain)),
                    );
                }
                if let Some(id) = open.filter(|_| kept) {
                    let this = this.clone();
                    menu = menu.item(
                        menu_item(t("Save as file…"), Some(IconName::File)).on_click(
                            move |_, _, cx| {
                                // Fails only when the window is gone.
                                let _ = this.update(cx, |this, cx| this.save_mail(id, cx));
                            },
                        ),
                    );
                }
                if designed {
                    let model = model.clone();
                    let name = if as_text {
                        t("Show design")
                    } else {
                        t("Show as text")
                    };
                    menu = menu.separator().item(
                        menu_item(
                            name,
                            Some(if as_text {
                                IconName::Image
                            } else {
                                IconName::File
                            }),
                        )
                        .on_click(move |_, _, cx| {
                            model.update(cx, |model, cx| {
                                model.as_text = !as_text;
                                cx.notify();
                            });
                        }),
                    );
                }
                if !kept {
                    return menu;
                }
                menu = menu
                    .separator()
                    .item(
                        menu_item(
                            if unread {
                                t("Mark as read")
                            } else {
                                t("Mark as unread")
                            },
                            Some(IconName::Mail),
                        )
                        .action(Box::new(keys::ToggleRead)),
                    )
                    .when(!flagged, |menu| {
                        menu.item(
                            menu_item(t("Pin"), Some(IconName::Flag))
                                .action(Box::new(keys::ToggleFlag)),
                        )
                    })
                    .item(mute_item(&model, muted))
                    .item(
                        match spam {
                            true => menu_item(t("Not spam"), Some(IconName::Tray)),
                            false => menu_item(t("Spam"), Some(IconName::Spam)),
                        }
                        .action(Box::new(keys::Spam)),
                    );
                menu = moving::menu_items(menu, &model, window, cx);
                menu = snooze::menu_items(menu, &model, window, cx).separator();
                if let (Some(id), Some(list)) = (open, &list) {
                    menu = menu.item(leave_list(&model, id, list));
                }
                if let Some(sender) = sender.clone() {
                    if !trusted {
                        menu = menu.item(
                            menu_item(t("Trust sender"), Some(IconName::Shield))
                                .on_click(send(Command::Trust(sender.clone()))),
                        );
                    }
                    menu = menu.item(mail_from(sender.clone()));
                    menu = menu.item(filter_from(sender.clone()));
                    menu = menu.item(
                        menu_item(t("Block sender"), Some(IconName::XCircle))
                            .danger()
                            .on_click(send(Command::Block(sender))),
                    );
                }
                menu
            },
        )
    }

    pub(super) fn subject(&self, opened: &Opened, cx: &Context<Self>) -> impl IntoElement + use<> {
        let look = cx.look();
        let together = self.model.read(cx).conversation.len() > 1;
        let subject = match opened.message.headers.subject.trim() {
            "" => t("(No subject)").into(),
            // The title of a conversation stays the same from mail to mail.
            subject if together => one_line(topic(subject)),
            subject => one_line(subject),
        };
        let shown = selectable("subject-text", subject.clone(), self.all.tint(look));
        title(shown, look.text_title())
            .id("subject")
            .role(Role::Heading)
            .aria_level(1)
            .aria_label(subject)
            .w_full()
            .line_clamp(3)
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
                if reader_is_wide(window, cx) {
                    long_date(date, &TimeZone::system())
                } else {
                    short_date(date, now(), &TimeZone::system())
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
        let tint = self.all.tint(&look);
        // Short enough to show in full.
        let whole = from.email.len() <= WHOLE && domain.len() > 1;
        let details: Rc<[(&'static str, String)]> = details(headers).into();
        let over_sender = details.clone();
        // A right click on who wrote offers what is about them.
        let (pointed, thing) = (self.pointed.clone(), Thing::Sender(from.email.clone()));
        // Always with the address: the name alone can say anything.
        let who = h_flex()
            .id("sender")
            .debug_selector(|| "sender".into())
            .on_hover(move |over, _, _| pointed.hover(&thing, *over))
            .tooltip(move |window, cx| everyone(over_sender.clone(), window, cx))
            .w_full()
            .min_w_0()
            // The address gets a line of its own if both do not fit.
            .flex_wrap()
            .gap_x_2()
            .when(from.name.is_some(), |who| {
                who.child(
                    div()
                        .min_w_0()
                        .max_w_full()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(selectable("from-name", one_line(from.label()), tint)),
                )
            })
            .child(
                // A long first part may be cut, the domain may not.
                h_flex()
                    .min_w_0()
                    .text_color(look.ink_secondary)
                    .child(div().min_w_0().truncate().map(|cut| match whole {
                        // In one piece, so that it is marked and copied in one.
                        true => cut.child(selectable("from-address", one_line(&from.email), tint)),
                        false => cut.child(selectable("from-local", one_line(before), tint)),
                    }))
                    .when(!whole, |address| {
                        address.child(div().flex_none().child(selectable(
                            "from-host",
                            domain,
                            tint,
                        )))
                    }),
            );
        // The list knows whether it is in spam, too.
        let model = self.model.read(cx);
        let proven = model
            .conversation
            .iter()
            .any(|row| model.open == Some(row.id) && row.proven);
        let to = names(&[headers.to.as_slice(), headers.cc.as_slice()].concat());
        h_flex()
            .w_full()
            .gap_3()
            .child(avatar(&from.email, proven, look.size(40.0), cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .text_size(look.text_body())
                    .child(who)
                    .child(
                        quiet()
                            .id("recipients")
                            .debug_selector(|| "recipients".into())
                            .tooltip(move |window, cx| everyone(details.clone(), window, cx))
                            .child(selectable("to", tf("To {to}", &[("to", &to)]), tint)),
                    ),
            )
            .child(quiet().flex_none().child(selectable("date", date, tint)))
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
