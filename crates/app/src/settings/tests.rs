use barre_core::protocol::{AiProvider, PinnedCertificate, ThemeChoice};
use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, px, size};

use super::*;
use crate::demo::DemoState;
use crate::model::{AiWay, Connecting};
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
fn ai_is_turned_on_and_off_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    pane.update(cx, |pane, cx| pane.show(Section::Ai, cx));
    cx.run_until_parked();
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let click = crate::reader::tests::click;
    let on = |cx: &VisualTestContext| {
        model.read_with(cx, |model, _| {
            let ai = model.settings.ai.as_ref();
            ai.map(|ai| ai.provider)
        })
    };
    assert_eq!(on(cx), Some(AiProvider::ChatGpt));
    for (way, provider) in [
        ("ai-chatgpt", AiProvider::ChatGpt),
        ("ai-claude", AiProvider::ClaudeCode),
        ("ai-openrouter", AiProvider::OpenRouter),
        ("ai-ollama", AiProvider::Ollama),
    ] {
        click("ai-off", cx);
        assert_eq!(on(cx), None);
        click(way, cx);
        assert_eq!(on(cx), Some(provider));
    }
    click("ai-off", cx);
    // Without a key nothing happens.
    click("ai-key", cx);
    assert_eq!(on(cx), None);
    let form = pane.read_with(cx, |pane, _| pane.ai.clone().unwrap());
    form.update_in(cx, |form, window, cx| form.type_key("key", window, cx));
    click("ai-key", cx);
    assert_eq!(on(cx), Some(AiProvider::Claude));
}

#[gpui::test]
fn waiting_for_the_browser_can_be_ended(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    pane.update(cx, |pane, cx| pane.show(Section::Ai, cx));
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let waits = |refused: Option<&str>| {
        Some(Connecting {
            way: AiWay::OpenRouter,
            refused: refused.map(Into::into),
        })
    };
    let show = |connecting, cx: &mut VisualTestContext| {
        model.update(cx, |model, cx| {
            model.settings.ai = None;
            model.connecting = connecting;
            cx.notify();
        });
        cx.run_until_parked();
    };
    show(waits(Some("No.")), cx);
    assert!(cx.debug_bounds("ai-error").is_some());
    assert!(cx.debug_bounds("ai-cancel").is_none());
    show(waits(None), cx);
    assert!(cx.debug_bounds("ai-error").is_none());
    // Both buttons stay in the smallest window.
    cx.simulate_resize(size(px(480.0), px(480.0)));
    cx.run_until_parked();
    let last = cx.debug_bounds("ai-openrouter").unwrap();
    assert!(last.right() < px(460.0), "{last:?}");
    crate::reader::tests::click("ai-cancel", cx);
    assert!(model.read_with(cx, |model, _| model.connecting.is_none()));
}

/// A focused row is clicked when the key goes up again.
fn press_enter(cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent { keystroke });
}

#[gpui::test]
fn sections_and_accounts_open_by_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    // "Back to mail" and "Accounts" come first.
    cx.simulate_keystrokes("tab tab tab");
    press_enter(cx);
    assert!(pane.read_with(cx, |pane, _| pane.section == Section::General));

    pane.update(cx, |pane, cx| pane.show(Section::Accounts, cx));
    cx.run_until_parked();
    let rest = vec!["tab"; Section::ALL.len() - 1].join(" ");
    cx.simulate_keystrokes(&rest);
    press_enter(cx);
    assert!(pane.read_with(cx, |pane, _| pane.account.is_some()));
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
fn a_click_on_a_segment_chooses_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    pane.update(cx, |pane, cx| pane.show(Section::General, cx));
    cx.run_until_parked();
    crate::reader::tests::click("segment-Dark", cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    assert!(model.read_with(cx, |model, _| model.settings.theme == ThemeChoice::Dark));
}

#[gpui::test]
fn a_segment_can_be_held_and_pulled_on(cx: &mut TestAppContext) {
    use gpui::{Modifiers, MouseButton};
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    pane.update(cx, |pane, cx| pane.show(Section::General, cx));
    cx.run_until_parked();
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let theme =
        |cx: &mut gpui::VisualTestContext| model.read_with(cx, |model, _| model.settings.theme);
    let mut middle = |name| cx.debug_bounds(name).unwrap().center();
    let (dark, light) = (middle("segment-Dark"), middle("segment-Light"));
    let none = Modifiers::default();
    let before = theme(cx);
    cx.simulate_mouse_down(dark, MouseButton::Left, none);
    assert_eq!(theme(cx), before);
    cx.simulate_mouse_move(light, MouseButton::Left, none);
    assert_eq!(theme(cx), before);
    cx.simulate_mouse_up(light, MouseButton::Left, none);
    assert_eq!(theme(cx), ThemeChoice::Light);
    // Not held any more.
    cx.simulate_mouse_move(dark, None, none);
    cx.simulate_mouse_up(dark, MouseButton::Left, none);
    assert_eq!(theme(cx), ThemeChoice::Light);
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

#[gpui::test]
fn an_accepted_certificate_is_listed_and_can_be_removed(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let pin = PinnedCertificate {
        host: "mail.home.example".into(),
        port: 993,
        sha256: [7; 32],
    };
    cx.update(|_, cx| page::change(&model, cx, |all| all.pinned_certificates = vec![pin]));
    cx.simulate_keystrokes("ctrl-,");
    let pane = shell.read_with(cx, |shell, _| shell.settings().cloned().unwrap());
    pane.update(cx, |pane, cx| pane.show(Section::Privacy, cx));
    cx.run_until_parked();
    let place = cx.debug_bounds("remove-pin").unwrap().center();
    let left = |cx: &VisualTestContext| {
        model.read_with(cx, |model, _| model.settings.pinned_certificates.len())
    };
    cx.simulate_click(place, gpui::Modifiers::default());
    cx.run_until_parked();
    // It asks first, because the account then stops working.
    assert_eq!(left(cx), 1);
    cx.dispatch_action(gpui_base::actions::Confirm { secondary: false });
    cx.run_until_parked();
    assert_eq!(left(cx), 0);
    assert!(cx.debug_bounds("remove-pin").is_none());
}

#[gpui::test]
fn a_filter_starts_with_the_sender_of_a_mail(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.update(|window, cx| {
        window.dispatch_action(
            Box::new(crate::keys::FilterFrom {
                address: "shop@example.com".into(),
            }),
            cx,
        );
    });
    cx.run_until_parked();
    let form = shell.read_with(cx, |shell, cx| {
        let page = shell.settings().expect("the settings");
        page.read(cx).filters_form()
    });
    let form = form.expect("the form");
    assert_eq!(
        form.read_with(cx, |form, cx| form.sender(cx)),
        "shop@example.com"
    );
}
