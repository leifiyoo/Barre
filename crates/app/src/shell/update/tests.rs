use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use gpui::{Entity, TestAppContext, VisualTestContext};

use barre_core::update::Tag;

use super::*;
use crate::demo::DemoState;
use crate::shell::tests::{model, open};

#[derive(Default)]
struct Fake {
    looked: AtomicU32,
    downloaded: AtomicU32,
    restarted: AtomicU32,
    quit: AtomicU32,
    cannot_install: bool,
    by_hand: Option<Tag>,
    offline: AtomicBool,
    nothing_newer: AtomicBool,
}

fn count(of: &AtomicU32) -> u32 {
    of.load(Ordering::Relaxed)
}

impl Updater for Fake {
    fn check(&self) -> Result<Option<Newer>, String> {
        self.looked.fetch_add(1, Ordering::Relaxed);
        match self.offline.load(Ordering::Relaxed) {
            true => Err("The update server did not answer.".into()),
            false => {
                let none = self.nothing_newer.load(Ordering::Relaxed);
                let version = Version::parse("9.1.0").filter(|_| !none);
                Ok(self
                    .by_hand
                    .map(Newer::ByHand)
                    .or(version.map(Newer::Install)))
            }
        }
    }

    fn download(&self) -> Result<(), String> {
        self.downloaded.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    fn restart(&self) -> Result<(), String> {
        self.restarted.fetch_add(1, Ordering::Relaxed);
        match self.cannot_install {
            true => Err("The disk is full.".into()),
            false => Ok(()),
        }
    }

    fn when_quitting(&self) {
        self.quit.fetch_add(1, Ordering::Relaxed);
    }
}

fn with(fake: Arc<Fake>, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(DemoState::Normal, cx);
    cx.run_until_parked();
    shell.update(cx, |shell, _| shell.updates.updater = Some(fake));
    (shell, cx)
}

fn pass(hours: u32, cx: &mut VisualTestContext) {
    for _ in 0..hours {
        cx.executor().advance_clock(HOUR);
        cx.run_until_parked();
    }
}

fn update(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Update {
    model(shell, cx, |model| model.update.clone())
}

fn ask(cx: &mut VisualTestContext) {
    cx.dispatch_action(keys::CheckForUpdates);
    cx.run_until_parked();
}

fn newest() -> Version {
    Version::parse("9.1.0").unwrap()
}

#[gpui::test]
fn it_looks_every_few_hours_and_downloads_once(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (shell, cx) = with(fake.clone(), cx);
    pass(EVERY - 1, cx);
    assert_eq!(count(&fake.looked), 0);
    pass(1, cx);
    assert_eq!(update(&shell, cx), Update::Ready(newest()));
    pass(EVERY, cx);
    assert_eq!((count(&fake.looked), count(&fake.downloaded)), (2, 1));
}

#[gpui::test]
fn the_button_says_how_the_look_went(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    fake.nothing_newer.store(true, Ordering::Relaxed);
    let (shell, cx) = with(fake.clone(), cx);
    ask(cx);
    assert_eq!(update(&shell, cx), Update::Current);
    fake.offline.store(true, Ordering::Relaxed);
    ask(cx);
    assert!(matches!(update(&shell, cx), Update::Failed(_)));
    fake.offline.store(false, Ordering::Relaxed);
    fake.nothing_newer.store(false, Ordering::Relaxed);
    ask(cx);
    assert_eq!(update(&shell, cx), Update::Ready(newest()));
}

#[gpui::test]
fn without_an_answer_it_tries_again_and_forgets_nothing(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    fake.offline.store(true, Ordering::Relaxed);
    let (shell, cx) = with(fake.clone(), cx);
    pass(EVERY, cx);
    assert!(matches!(update(&shell, cx), Update::Failed(_)));
    fake.offline.store(false, Ordering::Relaxed);
    pass(1, cx);
    assert_eq!(update(&shell, cx), Update::Ready(newest()));
    fake.offline.store(true, Ordering::Relaxed);
    pass(EVERY, cx);
    assert_eq!(update(&shell, cx), Update::Ready(newest()));
}

#[gpui::test]
fn the_card_can_wait_and_quitting_installs(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (shell, cx) = with(fake.clone(), cx);
    ask(cx);
    cx.dispatch_action(keys::OpenSettings);
    cx.run_until_parked();
    let card = |cx: &mut VisualTestContext| cx.debug_bounds("update-card");
    assert!(card(cx).is_some());
    shell.update(cx, |shell, cx| {
        shell.updates.later = Some(newest().to_string());
        cx.notify();
    });
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(update(&shell, cx), Update::Ready(newest()));
    shell.update_in(cx, |shell, window, cx| shell.quit(window, cx));
    cx.run_until_parked();
    assert_eq!((count(&fake.restarted), count(&fake.quit)), (0, 1));
}

#[gpui::test]
fn restart_installs_and_does_not_install_twice(cx: &mut TestAppContext) {
    let fake = Arc::new(Fake::default());
    let (_shell, cx) = with(fake.clone(), cx);
    ask(cx);
    cx.dispatch_action(keys::InstallUpdate);
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
    assert_eq!((count(&fake.restarted), count(&fake.quit)), (1, 0));
}

#[gpui::test]
fn a_failed_update_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
    let fake = Fake {
        cannot_install: true,
        ..Fake::default()
    };
    let (shell, cx) = with(Arc::new(fake), cx);
    ask(cx);
    cx.dispatch_action(keys::InstallUpdate);
    cx.run_until_parked();
    let reason = "The disk is full.".to_owned();
    assert_eq!(update(&shell, cx), Update::NotInstalled(newest(), reason));
    shell.update(cx, |shell, _| {
        shell.updates.updater = Some(Arc::<Fake>::default())
    });
    cx.dispatch_action(keys::InstallUpdate);
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

#[gpui::test]
fn a_copy_that_cannot_install_says_where_to_get_it(cx: &mut TestAppContext) {
    let tag = Tag::parse("v9.1.0-beta.2").unwrap();
    let fake = Arc::new(Fake {
        by_hand: Some(tag),
        ..Fake::default()
    });
    let (shell, cx) = with(fake.clone(), cx);
    ask(cx);
    assert_eq!(update(&shell, cx), Update::Out(tag));
    assert_eq!(count(&fake.downloaded), 0);
    cx.dispatch_action(keys::InstallUpdate);
    cx.run_until_parked();
    assert_eq!(count(&fake.restarted), 0);
}
