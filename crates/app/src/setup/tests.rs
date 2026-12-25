use barre_core::protocol::{Command, NotAdded};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use gpui_component::WindowExt;

use super::*;
use crate::demo::DemoState;
use crate::shell::Shell;
use crate::shell::tests::open;

fn setup(shell: &Entity<Shell>, cx: &VisualTestContext) -> Option<Entity<Setup>> {
    shell.read_with(cx, |shell, _| shell.setup().cloned())
}

/// A Barre without accounts.
fn fresh(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    shell.read_with(cx, |shell, cx| {
        shell.model().read(cx).send(Command::DeleteAllData);
    });
    cx.run_until_parked();
    (shell, cx)
}

#[gpui::test]
fn without_accounts_setup_opens_and_leads_to_the_passphrase(cx: &mut TestAppContext) {
    let (shell, cx) = fresh(cx);
    let page = setup(&shell, cx).unwrap();
    // There is nothing to go back to.
    cx.simulate_keystrokes("escape");
    assert!(setup(&shell, cx).is_some());

    cx.simulate_input("robin");
    cx.simulate_keystrokes("enter");
    page.read_with(cx, |page, _| {
        assert!(matches!(page.step, Step::Address) && page.error.is_some());
    });
    cx.simulate_input("@icloud.com");
    cx.simulate_keystrokes("enter");
    page.read_with(cx, |page, _| {
        assert!(matches!(page.step, Step::SignIn) && page.error.is_none());
        assert_eq!(page.provider, Provider::ICloud);
    });
    cx.simulate_keystrokes("enter");
    page.read_with(cx, |page, _| {
        assert_eq!(page.error.as_deref(), Some("Enter your password."));
    });
    cx.simulate_input("app-password");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert!(matches!(page.step, Step::Passphrase(_)))
    });
    // Without a passphrase, the question about updates still comes.
    page.update(cx, |page, cx| page.after_passphrase(cx));
    page.read_with(cx, |page, _| assert!(matches!(page.step, Step::Updates)));
    page.update(cx, |page, cx| page.check_updates(true, cx));
    cx.run_until_parked();
    // Then the offer to take mail links, which can be turned down.
    page.read_with(cx, |page, _| assert!(matches!(page.step, Step::MailApp)));
    let later = cx.debug_bounds("no-mail-app");
    match later {
        Some(button) => cx.simulate_click(button.center(), gpui::Modifiers::default()),
        None => page.update(cx, |_, cx| cx.emit(SetupDone)),
    }
    cx.run_until_parked();
    assert!(setup(&shell, cx).is_none());
    let model = shell.read_with(cx, |shell, _| shell.model().clone());
    let answer = model.read_with(cx, |model, _| model.settings.check_updates);
    assert_eq!(answer, Some(true));

    // An answer is asked for only once.
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    let page = setup(&shell, cx).unwrap();
    page.update(cx, |page, cx| page.after_passphrase(cx));
    page.read_with(cx, |page, _| assert!(matches!(page.step, Step::MailApp)));
}

#[gpui::test]
fn a_second_account_skips_the_passphrase(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    cx.simulate_input("robin@gmail.com");
    cx.simulate_keystrokes("enter");
    let page = setup(&shell, cx).unwrap();
    page.update_in(cx, |page, window, cx| page.go_on(window, cx));
    cx.run_until_parked();
    assert!(setup(&shell, cx).is_none());
    let accounts = shell.read_with(cx, |shell, cx| shell.model().read(cx).accounts.len());
    assert_eq!(accounts, 3);
}

#[gpui::test]
fn a_refused_sign_in_keeps_the_password(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    cx.simulate_input("robin@mail.example");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("secret");
    let page = setup(&shell, cx).unwrap();
    page.update_in(cx, |page, window, cx| {
        page.waiting = true;
        let why = NotAdded::Reason("The password is wrong.".into());
        page.not_added(why, window, cx);
        assert!(!page.waiting);
        assert_eq!(page.error.as_deref(), Some("The password is wrong."));
        assert_eq!(page.password.read(cx).value(), "secret");
    });
    // Everything fits the smallest window, with the server names open.
    page.update_in(cx, |page, window, cx| {
        page.servers = Some(cx.new(|cx| ServerForm::new("robin@mail.example", window, cx)));
    });
    cx.simulate_resize(size(px(480.0), px(480.0)));
    cx.run_until_parked();
    let servers = page.read_with(cx, |page, cx| {
        page.servers.as_ref().unwrap().read(cx).read(cx).unwrap()
    });
    assert_eq!(servers.imap.host, "imap.mail.example");
}

/// All questions that a server at home brings up.
#[gpui::test]
fn a_server_of_your_own_asks_for_names_and_trust(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    cx.simulate_input("robin@home.example");
    cx.simulate_keystrokes("enter");
    cx.simulate_input("secret");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let page = setup(&shell, cx).unwrap();
    page.read_with(cx, |page, cx| {
        assert!(page.error.as_ref().unwrap().contains("home.example"));
        assert!(page.servers.is_some() && !page.waiting);
        assert_eq!(page.password.read(cx).value(), "secret");
    });
    page.update_in(cx, |page, window, cx| page.go_on(window, cx));
    cx.run_until_parked();
    assert!(cx.update(|window, cx| window.has_active_dialog(cx)));
    // Closing it is a no.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(page.read_with(cx, |page, _| page.pins.is_empty() && !page.waiting));

    page.update_in(cx, |page, window, cx| page.go_on(window, cx));
    cx.run_until_parked();
    let pin = PinnedCertificate {
        host: "imap.home.example".into(),
        port: 993,
        sha256: [7; 32],
    };
    page.update(cx, |page, cx| page.accept(pin, cx));
    cx.run_until_parked();
    assert!(setup(&shell, cx).is_none());
    shell.read_with(cx, |shell, cx| {
        let accounts = &shell.model().read(cx).accounts;
        assert!(
            accounts
                .iter()
                .any(|one| one.address == "robin@home.example")
        );
    });
}

#[gpui::test]
fn the_same_certificate_for_sending_is_not_asked_about_again(cx: &mut TestAppContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    let page = setup(&shell, cx).unwrap();
    let pin = |port, byte| PinnedCertificate {
        host: "mail.home.example".into(),
        port,
        sha256: [byte; 32],
    };
    page.update_in(cx, |page, window, cx| {
        page.pins = vec![pin(993, 7)];
        page.waiting = true;
        page.not_added(NotAdded::Certificate(pin(465, 7)), window, cx);
        assert_eq!(page.pins.len(), 2);
        assert!(!window.has_active_dialog(cx));
        page.waiting = true;
        page.not_added(NotAdded::Certificate(pin(465, 8)), window, cx);
        assert!(window.has_active_dialog(cx));
    });
}

/// Adds an account while nobody answers in the browser.
fn at_the_browser<'a>(
    address: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<Shell>, Entity<Setup>, &'a mut VisualTestContext) {
    let (shell, cx) = open(DemoState::BrowserOpen, cx);
    shell.update_in(cx, |shell, window, cx| shell.open_setup(window, cx));
    cx.simulate_input(address);
    cx.simulate_keystrokes("enter");
    let page = setup(&shell, cx).unwrap();
    (shell, page, cx)
}

#[gpui::test]
fn the_wait_for_the_browser_can_be_cancelled(cx: &mut TestAppContext) {
    let (shell, page, cx) = at_the_browser("robin@gmail.com", cx);
    // There is no field to type in, but Enter goes on as everywhere.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    page.read_with(cx, |page, _| {
        assert!(page.waiting && page.page.is_some());
    });
    // The user came back from the browser. The page can still be opened again.
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    page.read_with(cx, |page, _| assert!(page.page.is_some()));
    page.update(cx, |page, cx| {
        page.stop_waiting(cx);
        assert!(!page.waiting && page.browser == Some(Service::Google));
        // The answer to a try that is over.
        page.open_page("https://accounts.example/", cx);
        assert_eq!(page.page, None);
    });
    // Another way in is one click away.
    page.update_in(cx, |page, window, cx| {
        page.browser = None;
        page.go_on(window, cx);
        assert_eq!(page.error.as_deref(), Some("Enter your password."));
        page.back(cx);
        assert!(matches!(page.step, Step::Address));
    });
    assert!(setup(&shell, cx).is_some());
}

#[gpui::test]
fn a_company_address_can_go_to_the_browser(cx: &mut TestAppContext) {
    let (_, page, cx) = at_the_browser("robin@work.example", cx);
    page.update(cx, |page, cx| {
        assert_eq!(page.browser, None);
        assert!(page.other_services(cx).is_some());
        page.sign_in_with(Service::Microsoft, cx);
    });
    cx.run_until_parked();
    page.update_in(cx, |page, window, cx| {
        assert!(page.waiting);
        page.not_added(NotAdded::Reason("No.".into()), window, cx);
        assert_eq!(page.browser, Some(Service::Microsoft));
        assert_eq!(page.error.as_deref(), Some("No."));
    });
}

#[gpui::test]
fn a_build_without_clients_offers_no_browser(cx: &mut TestAppContext) {
    let (_, page, cx) = at_the_browser("robin@outlook.com", cx);
    page.update(cx, |page, cx| {
        page.offered.clear();
        page.know(Some(Service::Microsoft));
        assert!(page.cannot_sign_in());
        page.know(Some(Service::Google));
        assert!(!page.cannot_sign_in() && page.browser.is_none());
        page.know(None);
        assert!(!page.cannot_sign_in() && page.other_services(cx).is_none());
    });
}

#[gpui::test]
fn outlook_without_a_client_asks_for_one(cx: &mut TestAppContext) {
    let (_, page, cx) = at_the_browser("robin@outlook.com", cx);
    page.update_in(cx, |page, window, cx| {
        page.offered.clear();
        page.know(Some(Service::Microsoft));
        page.focus_step(window, cx);
    });
    cx.simulate_input("secret");
    cx.simulate_keystrokes("enter");
    page.read_with(cx, |page, _| {
        assert!(page.error.as_ref().unwrap().contains("client ID") && !page.waiting);
    });
    page.update_in(cx, |page, window, cx| {
        let id = "0a1b2c3d-0000-1111-2222-333344445555";
        page.client
            .update(cx, |field, cx| field.set_value(id, window, cx));
        page.go_on(window, cx);
        assert_eq!(page.browser, Some(Service::Microsoft));
        assert!(page.waiting);
        assert_eq!(page.model.read(cx).settings.microsoft_client_id, id);
    });
}
