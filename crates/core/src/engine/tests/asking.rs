//! Claude is asked only with a key and after a click.

use secrecy::{ExposeSecret, SecretString};

use super::*;
use crate::protocol::{Asked, Question};

fn key(text: &str) -> Command {
    Command::SetAiKey(Some(SecretString::from(text)))
}

fn summary(number: i64) -> Command {
    Command::Ask(Question::Summary {
        id: MessageId(number),
        from: "Mia".into(),
        subject: "Lunch".into(),
        text: format!("text {number}"),
    })
}

impl Setup {
    fn questions(&self) -> usize {
        self.to.claude.lock().unwrap().asked.len()
    }

    fn kept_key(&self) -> Option<String> {
        let key = self.store().ai_key().unwrap();
        key.map(|key| key.expose_secret().to_owned())
    }
}

impl Running {
    fn has_ai(&self, on: bool) {
        self.wait("the settings", |event| match event {
            Event::Settings(settings) => (settings.ai == on).then_some(()),
            _ => None,
        });
    }

    fn answer(&self) -> (Asked, Result<String, String>) {
        self.wait("an answer", |event| match event {
            Event::Answer(asked, answer) => Some((asked, answer)),
            _ => None,
        })
    }
}

#[test]
fn a_key_is_tried_before_it_is_kept() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.has_ai(false);
    run.engine.send(key("wrong"));
    let reason = run.wait("a refusal", |event| match event {
        Event::AiKeyRefused(reason) => Some(reason),
        _ => None,
    });
    assert_eq!(reason, "Claude does not accept this key.");
    assert_eq!(setup.kept_key(), None);
    run.engine.send(key(" right\n"));
    run.has_ai(true);
    assert_eq!(setup.kept_key().as_deref(), Some("right"));
    // Neither the window nor old settings can say that there is one.
    let settings = Settings {
        ai: false,
        ..Settings::default()
    };
    run.engine.send(Command::SetSettings(Box::new(settings)));
    run.has_ai(true);
    run.engine.send(Command::SetAiKey(None));
    run.has_ai(false);
    assert_eq!(setup.kept_key(), None);
}

#[test]
fn nothing_is_asked_without_a_key() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.engine.send(summary(1));
    let (asked, answer) = run.answer();
    assert_eq!(asked, Asked::Summary(MessageId(1)));
    assert!(answer.unwrap_err().starts_with("Add your key"));
    assert_eq!(setup.questions(), 0);
}

#[test]
fn the_newest_question_counts() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.engine.send(key("right"));
    run.has_ai(true);
    setup.to.claude.lock().unwrap().silent = true;
    run.engine.send(summary(1));
    let end = Instant::now() + Duration::from_secs(5);
    while setup.questions() == 0 {
        assert!(Instant::now() < end, "nothing was asked");
        std::thread::sleep(Duration::from_millis(2));
    }
    setup.to.claude.lock().unwrap().silent = false;
    run.engine.send(summary(2));
    let (asked, answer) = run.answer();
    assert_eq!(asked, Asked::Summary(MessageId(2)));
    assert_eq!(answer.as_deref(), Ok("An answer."));
}
