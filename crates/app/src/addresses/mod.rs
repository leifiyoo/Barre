//! Hide My Email: an address of its own for every shop. Apple makes the ones that
//! really hide the user, on its own page. Barre makes the ones with a tag.

mod form;
mod list;
#[cfg(test)]
mod tests;

use std::time::Duration;

use barre_core::hidden::{random_end, tagged, takes_tags};
use barre_core::protocol::{Account, HiddenAddress};
use gpui::{
    AppContext, ClipboardItem, Context, Entity, EventEmitter, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Subscription, Task, Window,
};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::v_flex;

use crate::composer::{not_an_address, parse_recipients};
use crate::model::Model;
use crate::settings::{PAGE_WIDTH, change, quiet};
use crate::theme::ActiveLook;

/// How long a button says that it copied.
const COPIED: Duration = Duration::from_millis(1_500);
const LONGEST_LABEL: usize = 80;

/// Where an address comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Apple,
    Tag,
}

/// Show the mail that came to this address.
pub struct MailTo(pub String);

pub struct AddressesPane {
    model: Entity<Model>,
    way: Way,
    /// The place of the mailbox among those that take tags.
    mailbox: usize,
    label: Entity<InputState>,
    address: Entity<InputState>,
    /// The random end of the next address with a tag.
    end: Option<String>,
    error: Option<String>,
    /// The address that was just copied, until its button looks as before.
    copied: Option<(String, Task<()>)>,
    _changes: [Subscription; 3],
}

impl EventEmitter<MailTo> for AddressesPane {}

impl AddressesPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut field =
            |words: &'static str| cx.new(|cx| InputState::new(window, cx).placeholder(words));
        let label = field("Shop or site");
        let address = field("Paste the new address");
        let typed = |field: &Entity<InputState>, cx: &mut Context<Self>| {
            cx.subscribe_in(field, window, |this, _, event, window, cx| match event {
                InputEvent::Change => {
                    this.error = None;
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.add(window, cx),
                _ => {}
            })
        };
        Self {
            _changes: [
                cx.observe(&model, |_, _, cx| cx.notify()),
                typed(&label, cx),
                typed(&address, cx),
            ],
            model,
            way: Way::Apple,
            mailbox: 0,
            label,
            address,
            end: random_end(),
            error: None,
            copied: None,
        }
    }

    fn mailboxes(&self, cx: &Context<Self>) -> Vec<Account> {
        let all = self.model.read(cx).accounts.iter();
        all.filter(|account| takes_tags(account)).cloned().collect()
    }

    /// The address with a tag as it would be now.
    fn next(&self, cx: &Context<Self>) -> Option<String> {
        let all = self.mailboxes(cx);
        let mailbox = all.get(self.mailbox).or(all.first())?;
        tagged(&mailbox.address, &self.label(cx), self.end.as_deref()?)
    }

    fn label(&self, cx: &Context<Self>) -> String {
        let label = self.label.read(cx).value();
        label.trim().chars().take(LONGEST_LABEL).collect()
    }

    /// What the fields say, or a sentence about what is wrong.
    fn read(&self, cx: &Context<Self>) -> Result<HiddenAddress, String> {
        let label = self.label(cx);
        if label.is_empty() {
            return Err("Say where you use the address.".into());
        }
        let address = match self.way {
            Way::Tag => self.next(cx).ok_or("Barre could not make an address.")?,
            Way::Apple => {
                let text = self.address.read(cx).value();
                match parse_recipients(&text).as_slice() {
                    [Ok(one)] => one.email.clone(),
                    [] => return Err("Paste the address that Apple made.".into()),
                    _ => return Err(not_an_address(text.trim())),
                }
            }
        };
        let known = &self.model.read(cx).settings.hidden_addresses;
        let same = |one: &&HiddenAddress| one.address.eq_ignore_ascii_case(&address);
        match known.iter().find(same) {
            Some(one) => Err(format!("You already use this address for {}.", one.label)),
            None => Ok(HiddenAddress { address, label }),
        }
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let new = match self.read(cx) {
            Ok(new) => new,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        self.error = None;
        // It is needed in the form of the shop right after this.
        if self.way == Way::Tag {
            self.copy(new.address.clone(), cx);
        }
        change(&self.model, cx, |settings| {
            settings.hidden_addresses.insert(0, new);
        });
        self.end = random_end();
        for field in [&self.label, &self.address] {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
    }

    fn copy(&mut self, address: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(address.clone()));
        let over = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(COPIED).await;
            // Fails only when the page is closed.
            let _ = this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            });
        });
        self.copied = Some((address, over));
        cx.notify();
    }
}

impl Render for AddressesPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let page = v_flex()
            .w_full()
            .max_w(look.size(PAGE_WIDTH))
            .px_6()
            .py_10()
            .child(crate::ui::title("Hide My Email", look.text_title()))
            .child(
                quiet("Give every shop an address of its own.", cx)
                    .pt_2()
                    .pb_6(),
            )
            .child(self.form(window, cx))
            .child(self.list(cx));
        v_flex()
            .id("addresses")
            .role(Role::Main)
            .aria_label("Hide My Email")
            .size_full()
            .items_center()
            .overflow_y_scroll()
            .text_size(look.text())
            .child(page)
    }
}
