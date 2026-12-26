use super::*;

fn changed(to: [u8; 32]) -> Option<NetError> {
    Some(NetError::CertificateChanged { fingerprint: to })
}

#[test]
fn a_changed_certificate_waits_for_the_user() {
    let setup = Setup::new(1);
    setup.refuse(changed([7; 32]));
    let run = setup.start();
    let account = run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
    let AccountState::CertificateChanged { new, .. } = account.state else {
        panic!("another state");
    };
    assert_eq!(new, [7; 32]);
    let tries = setup.to.pins.lock().unwrap().len();
    std::thread::sleep(Duration::from_millis(1_200));
    assert_eq!(setup.to.pins.lock().unwrap().len(), tries);
    setup.refuse(None);
    // Not the one the user saw.
    run.engine
        .send(Command::TrustCertificate(account.id, [8; 32]));
    run.engine
        .send(Command::TrustCertificate(account.id, [7; 32]));
    run.rows(1);
    let pins = setup.to.pins.lock().unwrap()[tries..].to_vec();
    assert!(pins.iter().all(|pin| *pin == Some([7; 32])), "{pins:?}");
}

#[test]
fn a_rejected_password_stops_until_a_new_one_comes() {
    let setup = Setup::new(1);
    setup.refuse(Some(NetError::SignInRejected));
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::SignInExpired);
    // Providers lock accounts after a few wrong passwords.
    std::thread::sleep(Duration::from_millis(1_200));
    assert_eq!(setup.to.pins.lock().unwrap().len(), 1);
    setup.refuse(None);
    let login = NewLogin::Password("another".into());
    run.engine.send(Command::SignIn(account.id, login));
    run.rows(1);
}

#[test]
fn signing_out_keeps_the_mail_and_removing_deletes_it() {
    let setup = Setup::new(2);
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::Ready);
    run.rows(2);
    run.engine.send(Command::SignOut(account.id));
    run.state(|state| *state == AccountState::SignInExpired);
    while setup.to.open.load(Ordering::SeqCst) > 0 {
        std::thread::sleep(Duration::from_millis(2));
    }
    run.engine.send(Command::Show(View::AllInboxes));
    run.rows(2);
    run.engine.send(Command::RemoveAccount(account.id));
    run.rows(0);
    let files = |folder: PathBuf| {
        let folders = std::fs::read_dir(folder).unwrap();
        folders
            .flat_map(|one| std::fs::read_dir(one.unwrap().path()).unwrap())
            .count()
    };
    assert_eq!(files(setup.dir.path().join("mail")), 0);
}

#[test]
fn an_account_can_be_renamed() {
    let setup = Setup::new(0);
    let run = setup.start();
    let mut account = run.state(|state| *state == AccountState::Ready);
    account.name = "Home".into();
    run.engine.send(Command::UpdateAccount(account));
    run.wait("the name", |event| match event {
        Event::Accounts(all) => all.iter().any(|one| one.name == "Home").then_some(()),
        _ => None,
    });
}

/// The settings save with every key, and providers count sign-ins.
#[test]
fn writing_the_signature_does_not_sign_in_again() {
    let setup = Setup::new(1);
    let run = setup.start();
    let mut account = run.state(|state| *state == AccountState::Ready);
    // One connection works, one waits.
    while setup.to.open.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(2));
    }
    let sign_ins = || setup.to.pins.lock().unwrap().len();
    let before = sign_ins();
    account.signature = "Mia".into();
    run.engine.send(Command::UpdateAccount(account.clone()));
    run.state(|_| true);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(sign_ins(), before);
    // How far back mail is kept counts from the next sign-in.
    account.keep_offline = crate::protocol::KeepOffline::Month;
    run.engine.send(Command::UpdateAccount(account));
    while sign_ins() == before {
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// At some providers the user name is not the address.
#[test]
fn signing_in_again_uses_the_same_user_name() {
    let setup = Setup::new(1);
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::SignOut(account.id));
    run.state(|state| *state == AccountState::SignInExpired);
    setup.to.users.lock().unwrap().clear();
    let login = NewLogin::Password("another".into());
    run.engine.send(Command::SignIn(account.id, login));
    run.state(|state| *state == AccountState::Ready);
    let end = Instant::now() + Duration::from_secs(5);
    while setup.to.users.lock().unwrap().is_empty() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(setup.to.users.lock().unwrap()[0], "mia-login");
}

#[test]
fn looking_for_mail_does_not_try_a_rejected_password_again() {
    let setup = Setup::new(1);
    setup.refuse(Some(NetError::SignInRejected));
    let run = setup.start();
    run.state(|state| *state == AccountState::SignInExpired);
    run.engine.send(Command::Refresh);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(setup.to.pins.lock().unwrap().len(), 1);
}
