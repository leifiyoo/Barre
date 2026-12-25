//! An AI is asked only once it is connected, and after a click.

use secrecy::{ExposeSecret, SecretString};

use super::to_fake::an_ai;
use super::*;
use crate::protocol::{AiLogin, Asked, Question};

fn key(text: &str) -> Command {
    Command::ConnectAi(AiLogin::Key(SecretString::from(text)))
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
        self.to.ai.lock().unwrap().asked.len()
    }

    fn kept_key(&self) -> Option<String> {
        let ai = self.store().ai().unwrap();
        ai.map(|ai| ai.access.secret.unwrap().expose_secret().to_owned())
    }
}

impl Running {
    fn has_ai(&self, on: bool) {
        self.wait("the settings", |event| match event {
            Event::Settings(settings) => (settings.ai.is_some() == on).then_some(()),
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
        Event::AiRefused(reason) => Some(reason),
        _ => None,
    });
    assert_eq!(reason, "This key does not work.");
    assert_eq!(setup.kept_key(), None);
    run.engine.send(key("right"));
    run.has_ai(true);
    assert_eq!(setup.kept_key().as_deref(), Some("right"));
    // Neither the window nor old settings can say that there is one.
    let settings = Settings {
        ai: None,
        ..Settings::default()
    };
    run.engine.send(Command::SetSettings(Box::new(settings)));
    run.has_ai(true);
    run.engine.send(Command::DisconnectAi);
    run.has_ai(false);
    assert_eq!(setup.kept_key(), None);
}

#[test]
fn nothing_is_asked_without_an_ai() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.engine.send(summary(1));
    let (asked, answer) = run.answer();
    assert_eq!(asked, Asked::Summary(MessageId(1)));
    assert!(answer.unwrap_err().starts_with("Connect an AI"));
    assert_eq!(setup.questions(), 0);
}

#[test]
fn the_newest_question_counts() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.engine.send(key("right"));
    run.has_ai(true);
    setup.to.ai.lock().unwrap().silent = true;
    run.engine.send(summary(1));
    let end = Instant::now() + Duration::from_secs(5);
    while setup.questions() == 0 {
        assert!(Instant::now() < end, "nothing was asked");
        std::thread::sleep(Duration::from_millis(2));
    }
    setup.to.ai.lock().unwrap().silent = false;
    run.engine.send(summary(2));
    let (asked, answer) = run.answer();
    assert_eq!(asked, Asked::Summary(MessageId(2)));
    assert_eq!(answer.as_deref(), Ok("right says one."));
}

#[test]
fn the_chosen_model_answers() {
    let setup = Setup::new(0);
    setup.store().set_ai(&an_ai("right", 0)).unwrap();
    let run = setup.start();
    run.has_ai(true);
    // The window cannot make one up.
    for model in ["two", "three"] {
        run.engine.send(Command::SetAiModel(model.into()));
    }
    run.engine.send(summary(1));
    assert_eq!(run.answer().1.as_deref(), Ok("right says two."));
}

#[test]
fn a_sign_in_is_renewed_once_and_kept() {
    let setup = Setup::new(0);
    setup.store().set_ai(&an_ai("old", 1)).unwrap();
    let run = setup.start();
    run.has_ai(true);
    for number in [1, 2] {
        run.engine.send(summary(number));
        assert_eq!(run.answer().1.as_deref(), Ok("new says one."));
    }
    assert_eq!(setup.to.ai.lock().unwrap().renewed, [1]);
    assert_eq!(setup.kept_key().as_deref(), Some("new"));
    run.engine.send(Command::DisconnectAi);
    run.has_ai(false);
    let end = Instant::now() + Duration::from_secs(5);
    while setup.to.ai.lock().unwrap().revoked == 0 {
        assert!(Instant::now() < end, "ChatGPT was not told");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_sign_in_can_be_given_up_and_keeps_its_name() {
    let setup = Setup::new(0);
    let run = setup.start();
    setup.to.ai.lock().unwrap().silent = true;
    let mut pages = Vec::new();
    for _ in 0..2 {
        run.engine.send(Command::ConnectAi(AiLogin::ChatGpt));
        pages.push(run.wait("the browser", |event| match event {
            Event::OpenBrowser(page) => Some(page),
            _ => None,
        }));
        run.engine.send(Command::StopConnectingAi);
    }
    // The same computer both times.
    assert_eq!(pages[0], pages[1]);
    let end = Instant::now() + Duration::from_secs(5);
    while setup
        .store()
        .chatgpt_app()
        .unwrap()
        .is_none_or(|app| app.client_id.is_none())
    {
        assert!(Instant::now() < end, "the name was not kept");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(setup.kept_key(), None);
}
