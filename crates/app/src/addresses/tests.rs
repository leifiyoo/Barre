use barre_core::protocol::View;
use gpui::{Entity, TestAppContext, VisualTestContext};

use super::*;
use crate::demo::DemoState;
use crate::reader::tests::click;
use crate::shell::Shell;
use crate::shell::tests::open;

fn page(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<AddressesPane> {
    click("rail-Hide My Email", cx);
    shell.read_with(cx, |shell, _| shell.addresses().cloned().unwrap())
}

fn known(shell: &Entity<Shell>, cx: &VisualTestContext) -> Vec<HiddenAddress> {
    shell.read_with(cx, |shell, cx| {
        shell.model().read(cx).settings.hidden_addresses.clone()
    })
}

fn fill(field: &Entity<InputState>, text: &str, cx: &mut VisualTestContext) {
    let text = text.to_owned();
    cx.update(|window, cx| field.update(cx, |field, cx| field.set_value(text, window, cx)));
    cx.run_until_parked();
}

#[gpui::test]
fn an_address_with_a_tag_is_made_and_copied(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let before = known(&shell, cx).len();
    let page = page(&shell, cx);
    click("segment-With a tag", cx);
    click("add-address", cx);
    assert!(page.read_with(cx, |page, _| page.error.is_some()));
    let label = page.read_with(cx, |page, _| page.label.clone());
    fill(&label, "Alder & Pine", cx);
    click("add-address", cx);
    let new = known(&shell, cx);
    assert_eq!(
        (new.len(), new[0].label.as_str()),
        (before + 1, "Alder & Pine")
    );
    assert!(new[0].address.starts_with("studio+alderpine-"));
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_ref(), Some(&new[0].address));
    assert_eq!(label.read_with(cx, |label, _| label.value()), "");
}

#[gpui::test]
fn an_address_from_apple_is_kept_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let page = page(&shell, cx);
    let (label, address) = page.read_with(cx, |page, _| (page.label.clone(), page.address.clone()));
    click("open-icloud", cx);
    let opened = cx.opened_url().unwrap();
    assert!(opened.starts_with("https://www.icloud.com/"));
    let error = |cx: &mut VisualTestContext| {
        click("add-address", cx);
        page.read_with(cx, |page, _| page.error.clone())
    };
    fill(&label, "Library", cx);
    fill(&address, "not an address", cx);
    assert!(error(cx).unwrap().contains("not an address"));
    for (is_new, text) in [
        (true, "a.b-0c@icloud.example"),
        (false, "A.b-0c@icloud.example"),
    ] {
        fill(&label, "Library", cx);
        fill(&address, text, cx);
        assert_eq!(error(cx).is_none(), is_new);
    }
    let all = known(&shell, cx);
    let found = all.iter().filter(|one| one.label == "Library");
    assert_eq!(found.count(), 1);
}

#[gpui::test]
fn the_mail_of_an_address_is_one_click_away(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    page(&shell, cx);
    // The selector finds the last one that was drawn.
    let all = known(&shell, cx);
    let last = &all.last().unwrap().address;
    click("address-mail", cx);
    let view = shell.read_with(cx, |shell, cx| shell.model().read(cx).view.clone());
    assert_eq!(view, View::Search(format!("to:{last}")));
    assert!(shell.read_with(cx, |shell, _| shell.addresses().is_none()));
}

#[gpui::test]
fn escape_leads_back_to_the_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    page(&shell, cx);
    cx.simulate_keystrokes("escape");
    assert!(shell.read_with(cx, |shell, _| shell.addresses().is_none()));
    page(&shell, cx);
    // Settings and search open from here as well.
    cx.simulate_keystrokes("ctrl-,");
    assert!(shell.read_with(cx, |shell, _| shell.settings().is_some()));
}
