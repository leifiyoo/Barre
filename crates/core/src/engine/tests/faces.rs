//! Pictures of companies.

use super::*;
use crate::protocol::SenderPictures;
use crate::store::Face;

/// `width` pixels per side, as a BMP.
fn icon(width: u32) -> Vec<u8> {
    let pixels = (width * width * 4) as usize;
    let mut bytes = b"BM".to_vec();
    bytes.extend((54 + pixels as u32).to_le_bytes());
    bytes.extend([0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0]);
    bytes.extend([width.to_le_bytes(), width.to_le_bytes()].concat());
    bytes.extend([1, 0, 32, 0]);
    bytes.extend([0; 24]);
    bytes.extend([90].repeat(pixels));
    bytes
}

fn from(sender: &str, verdict: &str) -> Vec<u8> {
    format!(
        "Authentication-Results: mx.google.com; dmarc={verdict} header.from={sender}\r\n\
         Message-ID: <{verdict}@{sender}>\r\nFrom: Shop <news@{sender}>\r\n\
         To: me@example.com\r\nSubject: {verdict}\r\n\r\nHi"
    )
    .into_bytes()
}

impl Setup {
    fn has(&self, url: &str, file: Vec<u8>) {
        let mut web = self.to.web.lock().unwrap();
        web.pictures.insert(url.into(), file);
    }

    /// As a user who wants every logo.
    fn start_for_all(&self) -> Running {
        let run = self.start();
        run.choose(SenderPictures::All);
        run
    }

    fn asked_for(&self) -> Vec<String> {
        self.to.web.lock().unwrap().asked.clone()
    }
}

impl Running {
    fn choose(&self, sender_pictures: SenderPictures) {
        let settings = Settings {
            sender_pictures,
            ..Settings::default()
        };
        self.engine.send(Command::SetSettings(Box::new(settings)));
    }

    fn face(&self, site: &str) -> usize {
        self.engine.send(Command::Face(site.into()));
        self.wait("a face", |event| match event {
            Event::Face(found, face) if found == site => Some(face.rgba.len()),
            _ => None,
        })
    }

    /// Both mails with their verdict.
    fn proven(&self) -> Vec<(String, bool)> {
        self.wait("checked senders", |event| match event {
            Event::Rows(_, rows) if rows.len() == 2 && rows.iter().any(|row| row.proven) => {
                let rows = rows.into_iter();
                Some(rows.map(|row| (row.subject, row.proven)).collect())
            }
            _ => None,
        })
    }
}

#[test]
fn only_a_sender_that_the_provider_checked_is_proven() {
    let setup = Setup::at_gmail(0);
    for verdict in ["pass", "fail"] {
        setup
            .to
            .fake
            .deliver("INBOX", from("shop.example", verdict));
    }
    let run = setup.start();
    let mut rows = run.proven();
    rows.sort();
    assert_eq!(rows, [("fail".into(), false), ("pass".into(), true)]);
    drop(run);
    // Mail from before is checked when Barre starts.
    let store = setup.store();
    for id in [1, 2] {
        store.forget_proof(MessageId(id));
    }
    drop(store);
    setup.start().proven();
    // Nobody asked a site for that.
    assert!(setup.asked_for().is_empty());
}

#[test]
fn a_site_is_asked_once_and_its_picture_is_kept() {
    let setup = Setup::new(0);
    setup.has("https://shop.example/apple-touch-icon.png", icon(120));
    let run = setup.start_for_all();
    assert_eq!(run.face("shop.example"), 96 * 96 * 4);
    drop(run);
    let run = setup.start_for_all();
    run.face("shop.example");
    assert_eq!(setup.asked_for().len(), 1);
}

#[test]
fn the_start_page_names_the_icon() {
    let setup = Setup::new(0);
    let page =
        b"<link rel=icon href=/tiny.png><link rel=apple-touch-icon href=//cdn.example/i.png>";
    setup.has(
        "https://shop.example/apple-touch-icon.png",
        b"<html>".to_vec(),
    );
    setup.has("https://shop.example/", page.to_vec());
    setup.has("https://cdn.example/i.png", icon(180));
    let run = setup.start_for_all();
    run.face("shop.example");
    assert_eq!(
        setup.asked_for().last().unwrap(),
        "https://cdn.example/i.png"
    );
}

#[test]
fn some_sites_answer_only_with_www() {
    let setup = Setup::new(0);
    setup.has("https://www.shop.example/apple-touch-icon.png", icon(60));
    setup.start_for_all().face("shop.example");
}

#[test]
fn nobody_is_asked_without_the_setting_or_for_a_strange_name() {
    let setup = Setup::new(0);
    setup.has("https://shop.example/apple-touch-icon.png", icon(120));
    let run = setup.start();
    for site in [
        "mail.shop.example",
        "gmail.com",
        "localhost",
        "a/b.example",
        "",
    ] {
        run.engine.send(Command::Face(site.into()));
    }
    // It could be made for one mail, so not without being told to.
    run.engine.send(Command::Face("shop.example".into()));
    run.choose(SenderPictures::Never);
    run.engine.send(Command::Face("shop.example".into()));
    run.engine.send(Command::Find("nothing".into()));
    run.wait("an answer", |event| {
        matches!(event, Event::Found(..)).then_some(())
    });
    std::thread::sleep(Duration::from_millis(50));
    assert!(setup.asked_for().is_empty());
}

#[test]
fn a_well_known_or_trusted_site_is_asked_without_being_told() {
    let setup = Setup::new(0);
    for site in ["1001fonts.com", "shop.example"] {
        setup.has(&format!("https://{site}/apple-touch-icon.png"), icon(120));
    }
    let run = setup.start();
    run.face("1001fonts.com");
    let settings = Settings {
        trusted_senders: vec!["hello@mail.shop.example".into()],
        ..Settings::default()
    };
    run.engine.send(Command::SetSettings(Box::new(settings)));
    run.face("shop.example");
}

#[test]
fn a_stricter_choice_forgets_what_it_would_not_ask_for() {
    let setup = Setup::new(0);
    setup.has("https://shop.example/apple-touch-icon.png", icon(120));
    let run = setup.start_for_all();
    run.face("shop.example");
    run.choose(SenderPictures::WellKnown);
    run.wait("the choice", |event| match event {
        Event::Settings(new) => (new.sender_pictures == SenderPictures::WellKnown).then_some(()),
        _ => None,
    });
    drop(run);
    let kept = setup.store().face("shop.example", 0).unwrap();
    assert!(matches!(kept, Face::Unknown));
}

#[test]
fn a_logo_that_comes_with_barre_asks_nobody() {
    let setup = Setup::new(0);
    let run = setup.start();
    assert_eq!(run.face("paypal.com"), 96 * 96 * 4);
    assert!(setup.asked_for().is_empty());
}

#[test]
fn the_window_hears_how_many_logos_are_still_loading() {
    let setup = Setup::new(0);
    let run = setup.start_for_all();
    run.engine.send(Command::Face("shop.example".into()));
    for left in [1, 0] {
        run.wait("the count", |event| match event {
            Event::LogosLoading(found) if found == left => Some(()),
            _ => None,
        });
    }
}

/// Asks real sites, so it does not run by itself.
#[test]
#[ignore = "needs the internet"]
fn real_sites_have_pictures() {
    let dir = tempfile::tempdir().unwrap();
    let engine = MailEngine::start_with(
        dir.path().into(),
        Arc::new(MemorySecrets::default()),
        Arc::new(Plain::default()),
        OverTls::default(),
    );
    let run = Running {
        engine: engine.unwrap(),
    };
    let sites = std::env::var("SITES").unwrap_or_else(|_| "apple.com github.com".into());
    for site in sites.split_whitespace() {
        let start = Instant::now();
        run.engine.send(Command::Face(site.into()));
        while start.elapsed() < Duration::from_secs(6) {
            match run.engine.events.try_recv() {
                Ok(Event::Face(found, face)) if found == site => {
                    println!("{site}: {} ms", start.elapsed().as_millis());
                    if let Ok(to) = std::env::var("FACES") {
                        std::fs::write(Path::new(&to).join(site), &face.rgba).unwrap();
                    }
                    break;
                }
                _ => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }
}
