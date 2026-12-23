use barre_core::protocol::ThemeChoice;
use gpui::{TestAppContext, px, size};

use super::*;
use crate::demo::DemoState;
use crate::shell::tests::open;

#[gpui::test]
fn every_section_draws_at_every_size(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    for (width, height) in [(1600.0, 900.0), (480.0, 480.0)] {
        cx.simulate_resize(size(px(width), px(height)));
        for (section, ..) in Section::ALL {
            pane.update(cx, |pane, cx| pane.show(section, cx));
            cx.run_until_parked();
        }
    }
}

#[gpui::test]
fn a_change_applies_at_once_and_reaches_the_engine(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    cx.update(|_, cx| page::change(&model, cx, |all| all.theme = ThemeChoice::Dark));
    cx.run_until_parked();
    assert!(cx.update(|_, cx| cx.look().canvas.l < 0.5));
}

#[gpui::test]
fn an_account_is_renamed_and_its_page_closes_when_it_is_gone(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let account = model.read_with(cx, |model, _| model.accounts[0].clone());
    pane.update_in(cx, |pane, window, cx| {
        pane.open_account(account.id, window, cx)
    });
    let form = pane.read_with(cx, |pane, _| pane.account.clone().unwrap());
    form.update_in(cx, |form, window, cx| form.type_name("Home", window, cx));
    cx.run_until_parked();
    model.read_with(cx, |model, cx| {
        let _ = cx;
        assert_eq!(model.accounts[0].name, "Home");
        assert_eq!(model.accounts[0].signature, account.signature);
        model.send(barre_core::protocol::Command::RemoveAccount(account.id));
    });
    cx.run_until_parked();
    assert!(pane.read_with(cx, |pane, _| pane.account.is_none()));
}
