//! Barre connects only to what `docs/security.md` lists.

use barre_net::Found;

use super::adding::new;
use super::outbox::mail;
use super::*;
use crate::protocol::Ticket;

/// Everything in it wants to be loaded when somebody opens the mail.
const HOSTILE: &str = "Message-ID: <hostile@x>\r\nFrom: Eve <eve@evil.example>\r\n\
    To: me@example.com\r\nSubject: hostile\r\n\
    Return-Receipt-To: eve@evil.example\r\nDisposition-Notification-To: eve@evil.example\r\n\
    X-Confirm-Reading-To: eve@evil.example\r\n\
    List-Unsubscribe: <https://evil.example/leave>\r\n\
    List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n\
    Content-Type: text/html\r\n\r\n\
    <html><head><meta http-equiv=refresh content='0;url=https://evil.example/1'>\
    <link rel=stylesheet href='https://evil.example/2'><link rel=dns-prefetch href='//evil.example'>\
    <style>@import 'https://evil.example/3';p{background:url(https://evil.example/4)}</style>\
    <base href='https://evil.example/'></head><body background='https://evil.example/5'>\
    <p style='background-image:url(https://evil.example/6)'>Hi</p>\
    <img src='https://evil.example/7.png' srcset='https://evil.example/8.png 2x' width=1 height=1>\
    <img src='https://evil.example/large.png'>\
    <iframe src='https://evil.example/9'></iframe><object data='https://evil.example/10'></object>\
    <video poster='https://evil.example/11' src='https://evil.example/12' autoplay></video>\
    <svg><image href='https://evil.example/13'/></svg>\
    <form action='https://evil.example/14'><input type=image src='https://evil.example/15'></form>\
    <script>fetch('https://evil.example/16')</script></body></html>";

impl Setup {
    fn visited(&self) -> Vec<String> {
        self.to.visited.lock().unwrap().iter().cloned().collect()
    }
}

#[test]
fn opening_a_hostile_mail_reaches_nobody() {
    let list = include_bytes!("../../../../mime/tests/mails/list.eml");
    let files = include_bytes!("../../../../mime/tests/mails/files.eml");
    let setup = Setup::with_mail(&[HOSTILE.into(), list.to_vec(), files.to_vec()]);
    let key = secrecy::SecretString::from("right");
    setup.store().set_ai_key(Some(&key)).unwrap();
    let run = setup.start();
    for row in run.rows(3) {
        run.opened(row.id);
        run.settle();
    }
    // Claude is among those that a mail does not reach, with or without a key.
    assert_eq!(setup.visited(), ["mail.example.com"]);
    assert_eq!(setup.sent().len(), 0);
}

#[test]
fn a_whole_session_reaches_only_listed_hosts() {
    let setup = Setup::with_mail(&[HOSTILE.into()]);
    let server = |host: &str, port| Found {
        host: host.into(),
        port,
        security: barre_net::Security::Tls,
        user: barre_net::UserName::Address,
    };
    *setup.to.found.lock().unwrap() = Some(Discovered {
        imap: server("in.home.example", 993),
        smtp: server("out.home.example", 465),
    });
    let run = setup.ready();
    run.add(new("me@home.example"));
    run.wait("both accounts", |event| match event {
        Event::Accounts(accounts) => {
            let ready = |account: &Account| account.state == AccountState::Ready;
            (accounts.len() == 2 && accounts.iter().all(ready)).then_some(())
        }
        _ => None,
    });
    run.engine.send(Command::Show(View::AllInboxes));
    let id = run.rows(2)[0].id;
    run.opened(id);
    run.engine.send(Command::Send(Ticket(1), mail("one")));
    let end = Instant::now() + Duration::from_secs(5);
    while setup.sent().is_empty() {
        assert!(Instant::now() < end, "not sent");
        std::thread::sleep(Duration::from_millis(5));
    }
    run.engine.send(Command::SearchServer("hostile".into()));
    run.wait("an answer", |event| {
        matches!(event, Event::Searched { .. }).then_some(())
    });
    let quiet = [
        "autoconfig.thunderbird.net",
        "home.example",
        "in.home.example",
        "mail.example.com",
        "out.home.example",
    ];
    assert_eq!(setup.visited(), quiet);
    // Only a click reaches the sender.
    run.engine.send(Command::LoadImages(id));
    let end = Instant::now() + Duration::from_secs(5);
    while !setup.visited().contains(&"evil.example".to_owned()) {
        assert!(Instant::now() < end, "no picture was asked for");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(setup.visited().len(), quiet.len() + 1);
}
