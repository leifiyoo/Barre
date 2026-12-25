//! Hide My Email: type the name of a shop and get an address for it.

use std::time::Duration;

use barre_core::hidden::{random_end, tagged, takes_tags};
use barre_core::protocol::HiddenAddress;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Entity, EventEmitter, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Render, SharedString, Styled, Subscription,
    Task, Window, div,
};
use gpui_component::button::ButtonVariant;
use gpui_component::input::{InputEvent, InputState};
use gpui_component::{Disableable, WindowExt, h_flex, v_flex};

use super::page::{change, group, quiet, row_with_note};
use crate::model::Model;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{avatar, field, icon_button, plain_button, primary_button};

/// Apple offers no other way in for programs.
const APPLE: &str = "https://www.icloud.com/icloudplus";
/// How long a button says that it copied.
const COPIED: Duration = Duration::from_millis(1_500);
const LONGEST_LABEL: usize = 80;

/// Show the mail that came to this address.
pub struct MailTo(pub String);

pub struct HiddenPane {
    model: Entity<Model>,
    label: Entity<InputState>,
    /// The random end of the next address.
    end: Option<String>,
    /// The address that was just copied, until its button looks as before.
    copied: Option<(String, Task<()>)>,
    _changes: [Subscription; 2],
}

impl EventEmitter<MailTo> for HiddenPane {}

impl HiddenPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let label = cx.new(|cx| InputState::new(window, cx).placeholder("Which shop is it for?"));
        Self {
            _changes: [
                cx.observe(&model, |_, _, cx| cx.notify()),
                cx.subscribe_in(&label, window, |this, _, event, window, cx| match event {
                    InputEvent::Change => cx.notify(),
                    InputEvent::PressEnter { .. } => this.create(window, cx),
                    _ => {}
                }),
            ],
            model,
            label,
            end: random_end(),
            copied: None,
        }
    }

    /// The mailbox that new addresses lead to: the one that new mail is sent from, if
    /// it takes them.
    fn mailbox(&self, cx: &App) -> Option<String> {
        let model = self.model.read(cx);
        let usual = model.settings.default_account;
        let mut all = model.accounts.iter().filter(|one| takes_tags(one));
        let first = all.clone().next();
        let found = all.find(|one| Some(one.id) == usual).or(first)?;
        Some(found.address.clone())
    }

    /// What "Create" would make now.
    fn next(&self, cx: &App) -> Option<HiddenAddress> {
        let label = self.label.read(cx).value();
        let label: String = label.trim().chars().take(LONGEST_LABEL).collect();
        let address = tagged(&self.mailbox(cx)?, &label, self.end.as_deref()?)?;
        (!label.is_empty()).then_some(HiddenAddress { address, label })
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(new) = self.next(cx) else { return };
        // It is needed in the form of the shop right after this.
        self.copy(new.address.clone(), cx);
        change(&self.model, cx, |settings| {
            settings.hidden_addresses.insert(0, new);
        });
        self.end = random_end();
        self.label
            .update(cx, |label, cx| label.set_value("", window, cx));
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

    fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let ready = self.next(cx).is_some();
        h_flex()
            .w_full()
            .py_3()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field(&self.label, "Shop or site", cx)),
            )
            .child(
                primary_button("create-address", "Create")
                    .h(cx.look().size(44.0))
                    .disabled(!ready)
                    .debug_selector(|| "create-address".into())
                    .on_click(cx.listener(|this, _, window, cx| this.create(window, cx))),
            )
            .into_any_element()
    }

    fn line(&self, one: &HiddenAddress, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let HiddenAddress { address, label } = one.clone();
        let id = |name: &str| SharedString::from(format!("{name}-{address}"));
        let is_copied = self.copied.as_ref().is_some_and(|(one, _)| *one == address);
        let (icon, name) = match is_copied {
            true => (IconName::Check, "Copied"),
            false => (IconName::Copy, "Copy address"),
        };
        let copy = icon_button(id("copy"), icon, name).on_click(cx.listener({
            let address = address.clone();
            move |this, _, _, cx| this.copy(address.clone(), cx)
        }));
        // The check comes in with a short fade, and so does the icon after it.
        let copy = motion::swap(div().child(copy), (id("copied"), usize::from(is_copied)));
        let mail =
            icon_button(id("mail"), IconName::Tray, "Show its mail").on_click(cx.listener({
                let address = address.clone();
                move |_, _, _, cx| cx.emit(MailTo(address.clone()))
            }));
        let remove = icon_button(id("remove"), IconName::Trash, "Remove").on_click({
            let (model, one) = (self.model.clone(), one.clone());
            move |_, window, cx| ask_remove(&model, &one, window, cx)
        });
        let name = div()
            .truncate()
            .font_weight(FontWeight::MEDIUM)
            .child(label);
        let below = quiet(address.clone(), cx)
            .truncate()
            .text_size(look.text_small());
        let line = h_flex()
            .w_full()
            .min_h(look.size(60.0))
            .gap_3()
            .child(avatar(&address, false, look.size(36.0), cx))
            .child(v_flex().flex_1().min_w_0().child(name).child(below))
            .child(
                h_flex()
                    .flex_none()
                    .gap_1()
                    .text_color(look.ink_secondary)
                    .child(copy)
                    .child(div().debug_selector(|| "address-mail".into()).child(mail))
                    .child(remove),
            );
        motion::arrive(line, id("line")).into_any_element()
    }
}

impl Render for HiddenPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Only Apple can hide the address itself. The ones made here still show it.
        let apple = row_with_note(
            "Hide your address completely",
            "Needs iCloud+",
            div().debug_selector(|| "open-icloud".into()).child(
                plain_button("open-icloud", "Open iCloud").on_click(|_, _, cx| cx.open_url(APPLE)),
            ),
            cx,
        );
        let form = self.mailbox(cx).is_some().then(|| self.form(cx));
        let known = self.model.read(cx).settings.hidden_addresses.clone();
        let known: Vec<_> = known.iter().map(|one| self.line(one, cx)).collect();
        let rows = form.into_iter().chain([apple.into_any_element()]);
        v_flex()
            .w_full()
            .gap_6()
            .child(group(rows, cx))
            .when(!known.is_empty(), |page| page.child(group(known, cx)))
    }
}

fn ask_remove(model: &Entity<Model>, one: &HiddenAddress, window: &mut Window, cx: &mut App) {
    let (model, one) = (model.clone(), one.clone());
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let (model, address) = (model.clone(), one.address.clone());
        dialog
            .confirm()
            .title(format!("Remove the address for {}?", one.label))
            .description("Mail to it still arrives.")
            .ok_text("Remove")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                change(&model, cx, |settings| {
                    settings
                        .hidden_addresses
                        .retain(|one| one.address != address);
                });
                true
            })
    });
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::View;
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;
    use crate::demo::DemoState;
    use crate::reader::tests::click;
    use crate::shell::Shell;
    use crate::shell::tests::open;

    fn known(shell: &Entity<Shell>, cx: &VisualTestContext) -> Vec<HiddenAddress> {
        shell.read_with(cx, |shell, cx| {
            shell.model().read(cx).settings.hidden_addresses.clone()
        })
    }

    #[gpui::test]
    fn an_address_is_made_and_copied(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.dispatch_action(crate::keys::ShowAddresses);
        cx.run_until_parked();
        let before = known(&shell, cx).len();
        // Without a name there is nothing to make.
        click("create-address", cx);
        assert_eq!(known(&shell, cx).len(), before);
        let page = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
        let page = page.read_with(cx, |page, _| page.hidden.as_ref().unwrap().0.clone());
        let label = page.read_with(cx, |page, _| page.label.clone());
        cx.update(|window, cx| {
            label.update(cx, |label, cx| label.set_value("Alder & Pine", window, cx));
        });
        cx.run_until_parked();
        click("create-address", cx);
        let new = known(&shell, cx);
        assert_eq!(new.len(), before + 1);
        assert_eq!(new[0].label, "Alder & Pine");
        assert!(new[0].address.starts_with("studio+alderpine-"));
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_ref(), Some(&new[0].address));
        assert_eq!(label.read_with(cx, |label, _| label.value()), "");
    }

    #[gpui::test]
    fn the_mail_of_an_address_is_one_click_away(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.dispatch_action(crate::keys::ShowAddresses);
        cx.run_until_parked();
        // The selector finds the last one that was drawn.
        let all = known(&shell, cx);
        let last = &all.last().unwrap().address;
        click("address-mail", cx);
        let view = shell.read_with(cx, |shell, cx| shell.model().read(cx).view.clone());
        assert_eq!(view, View::Search(format!("to:{last}")));
        assert!(shell.read_with(cx, |shell, _| shell.settings().is_none()));
    }

    #[gpui::test]
    fn apple_makes_the_ones_that_really_hide(cx: &mut TestAppContext) {
        let (_, cx) = open(DemoState::Normal, cx);
        cx.dispatch_action(crate::keys::ShowAddresses);
        cx.run_until_parked();
        click("open-icloud", cx);
        assert!(
            cx.opened_url()
                .unwrap()
                .starts_with("https://www.icloud.com/")
        );
    }
}
