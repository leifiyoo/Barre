//! What a right click on the open message offers.

use barre_i18n::t;
use std::cell::RefCell;
use std::rc::Rc;

use barre_core::mime::{Attachment, Link, mailto};
use barre_core::protocol::{Command, ConfirmLinks, MessageId, Opened};
use gpui::prelude::FluentBuilder;
use gpui::{App, ClipboardItem, Context, Window};
use gpui_base::TextSelection;
use gpui_component::menu::{PopupMenu, PopupMenuItem};

use super::attachments::is_program;
use super::{ReaderPane, links};
use crate::keys;
use crate::model::Design;
use crate::theme::IconName;
use crate::ui::menu_item;

/// Something in a message that has a menu of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Thing {
    Link(Link),
    File(Attachment),
    /// The address of the sender.
    Sender(String),
}

/// What is under the pointer. One menu covers the whole message, so it has to know.
#[derive(Clone, Default)]
pub struct Pointed(Rc<RefCell<Option<Thing>>>);

impl Pointed {
    /// The next thing may be entered before the last one is left, so leaving takes
    /// away only itself.
    pub fn hover(&self, thing: &Thing, over: bool) {
        let mut place = self.0.borrow_mut();
        if over {
            *place = Some(thing.clone());
        } else if place.as_ref() == Some(thing) {
            *place = None;
        }
    }

    pub fn point(&self, thing: Option<Thing>) {
        *self.0.borrow_mut() = thing;
    }

    pub fn get(&self) -> Option<Thing> {
        self.0.borrow().clone()
    }
}

fn copy(text: String) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))
}

fn item(name: &'static str, icon: IconName) -> PopupMenuItem {
    menu_item(name, Some(icon))
}

/// What should happen to mail of one person.
pub fn filter_from(address: String) -> PopupMenuItem {
    item(t("Filter mail from sender…"), IconName::Tray)
        .action(Box::new(keys::FilterFrom { address }))
}

/// All mail of one person, as a search.
pub(super) fn mail_from(address: String) -> PopupMenuItem {
    item(t("All mail from sender"), IconName::Search).action(Box::new(keys::MailFrom { address }))
}

fn link_items(menu: PopupMenu, link: Link, confirm: ConfirmLinks) -> PopupMenu {
    let address = mailto(&link.url).map(|_| {
        let address = link.url.split_once(':').map_or("", |(_, rest)| rest);
        address.split('?').next().unwrap_or_default().to_owned()
    });
    let (open, copied, text) = match address {
        Some(address) => (t("Write a mail"), t("Copy address"), address),
        None => (t("Open link"), t("Copy link"), link.url.clone()),
    };
    menu.item(
        item(open, IconName::External).on_click(move |_, window, cx| {
            // With the same questions as a click on the link.
            links::click(&link, confirm, window, cx);
        }),
    )
    .item(item(copied, IconName::Link).on_click(copy(text)))
}

impl ReaderPane {
    /// Builds the menu when it opens: the selection is gone after the click.
    pub(super) fn message_menu(
        &self,
        opened: &Opened,
        cx: &Context<Self>,
    ) -> impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + use<> {
        let model = self.model.read(cx);
        let confirm = model.settings.confirm_links;
        let id = model.open;
        let designed = !matches!(model.design, Design::None) && !model.as_text;
        let text = opened.message.text.trim().to_owned();
        let pointed = self.pointed.clone();
        let this = cx.entity().downgrade();
        move |menu, window, cx| {
            let menu = match (pointed.get(), id) {
                (Some(Thing::Link(link)), _) => link_items(menu, link, confirm).separator(),
                (Some(Thing::File(file)), Some(id)) => {
                    let (this, opened) = (this.clone(), file.clone());
                    return menu
                        .when(!is_program(&file), |menu| {
                            let this = this.clone();
                            menu.item(item(t("Open"), IconName::External).on_click(
                                move |_, _, cx| {
                                    // Fails only when the window is gone.
                                    let _ = this.update(cx, |this, cx| {
                                        this.open_file(id, opened.part, cx);
                                    });
                                },
                            ))
                        })
                        .item(item(t("Save as…"), IconName::Download).on_click(
                            move |_, window, cx| {
                                // Fails only when the window is gone.
                                let _ = this.update(cx, |this, cx| {
                                    this.save(id, &file, window, cx);
                                });
                            },
                        ));
                }
                (Some(Thing::Sender(address)), _) => {
                    let selected = TextSelection::selected_text(window, cx).trim().to_owned();
                    return menu
                        .when(!selected.is_empty(), |menu| {
                            menu.item(item(t("Copy"), IconName::Copy).on_click(copy(selected)))
                        })
                        .item(mail_from(address.clone()))
                        .item(filter_from(address.clone()))
                        .item(item(t("Copy address"), IconName::Copy).on_click(copy(address)));
                }
                _ => menu,
            };
            let selected = TextSelection::selected_text(window, cx).trim().to_owned();
            let menu = menu.item(
                item(t("Copy"), IconName::Copy)
                    .disabled(selected.is_empty())
                    .on_click(copy(selected)),
            );
            let menu = if designed {
                let this = this.clone();
                menu.item(
                    item(t("Show as text"), IconName::File).on_click(move |_, _, cx| {
                        // Fails only when the window is gone.
                        let _ = this.update(cx, |this, cx| this.show_as_text(true, cx));
                    }),
                )
            } else {
                menu
            };
            menu.item(
                item(t("Copy all text"), IconName::List)
                    .disabled(text.is_empty())
                    .on_click(copy(text.clone())),
            )
            .separator()
            .item(menu_item(t("Reply"), Some(IconName::Reply)).action(Box::new(keys::Reply)))
            .item(
                menu_item(t("Reply all"), Some(IconName::ReplyAll))
                    .action(Box::new(keys::ReplyAll)),
            )
            .item(menu_item(t("Forward"), Some(IconName::Forward)).action(Box::new(keys::Forward)))
            .item(
                menu_item(t("Print or save as PDF…"), Some(IconName::File))
                    .action(Box::new(keys::Print)),
            )
        }
    }

    pub(super) fn show_as_text(&mut self, as_text: bool, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.as_text = as_text;
            cx.notify();
        });
    }

    /// In the program that Windows knows for it.
    pub(super) fn open_file(&mut self, id: MessageId, part: u32, cx: &mut Context<Self>) {
        let open = Command::OpenAttachment { id, part };
        self.model.read(cx).send(open);
    }
}
