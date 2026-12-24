//! When Barre looks for a newer version, and how it makes way for it.

use std::sync::Arc;
use std::time::Duration;

use gpui::{AppContext, Context, Task, Window};

use super::Shell;
use super::pages::Page;
use crate::args::Args;
use crate::keys;
use crate::settings::Section;
use crate::updates::{self, Invented, Update, Updater};

/// How often Barre sees whether it is time to look. The computer may have slept.
const HOUR: Duration = Duration::from_secs(60 * 60);
const DAY: u32 = 24;

pub struct Updates {
    /// `None` if this build cannot update itself.
    updater: Option<Arc<dyn Updater>>,
    /// Since the last look. `None` before the first one.
    hours: Option<u32>,
    /// Looks for a version or gets it. One of both at a time.
    work: Option<Task<()>>,
    _hourly: Task<()>,
}

impl Updates {
    pub fn new(args: &Args, cx: &mut Context<Shell>) -> Self {
        let updater = match args.demo || cfg!(test) {
            true => Some(Box::new(Invented(args.state)) as Box<dyn Updater>),
            false => updates::from_the_web(),
        };
        let hourly = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(HOUR).await;
                let passed = this.update(cx, |this, cx| {
                    if let Some(hours) = &mut this.updates.hours {
                        *hours += 1;
                    }
                    this.look_for_update(cx);
                });
                if passed.is_err() {
                    break;
                }
            }
        });
        Self {
            updater: updater.map(Arc::from),
            hours: None,
            work: None,
            _hourly: hourly,
        }
    }

    pub fn possible(&self) -> bool {
        self.updater.is_some()
    }
}

impl Shell {
    /// Looks at the start and then once a day, if the user wants that. Also as
    /// soon as the user turns it on.
    pub(super) fn look_for_update(&mut self, cx: &mut Context<Self>) {
        if self.model.read(cx).settings.check_updates != Some(true) {
            // Turned on again, it looks at once.
            self.updates.hours = None;
            return;
        }
        let waits = self.updates.hours.is_some_and(|hours| hours < DAY);
        let Some(updater) = self.updates.updater.clone().filter(|_| !waits) else {
            return;
        };
        if matches!(self.model.read(cx).update, Update::Installing(_)) {
            return;
        }
        self.updates.hours = Some(0);
        let found = cx.background_spawn(async move { updater.check() });
        self.updates.work = Some(cx.spawn(async move |this, cx| {
            let update = match found.await {
                Ok(Some(version)) => Update::Found(version),
                Ok(None) => Update::None,
                Err(reason) => Update::Unknown(reason),
            };
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| this.show_update(update, cx));
        }));
    }

    fn show_update(&mut self, update: Update, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.update = update;
            cx.notify();
        });
    }

    /// Barre ends when the installer runs, and the installer starts it again.
    pub(super) fn on_install_update(
        &mut self,
        _: &keys::InstallUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let update = &self.model.read(cx).update;
        let version = match update {
            Update::Found(version) | Update::NotInstalled(version, _) => *version,
            _ => return,
        };
        let Some(updater) = self.updates.updater.clone() else {
            return;
        };
        self.show_update(Update::Installing(version), cx);
        let started = cx.background_spawn(async move { updater.install() });
        self.updates.work = Some(cx.spawn_in(window, async move |this, cx| {
            let started = started.await;
            // Fails only when the window is gone.
            let _ = this.update_in(cx, |this, window, cx| match started {
                Ok(()) => {
                    this.leave(cx);
                    window.remove_window();
                }
                Err(reason) => this.show_update(Update::NotInstalled(version, reason), cx),
            });
        }));
    }

    pub(super) fn on_show_update(
        &mut self,
        _: &keys::ShowUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.page, Page::Mail) {
            self.on_settings(&keys::OpenSettings, window, cx);
        }
        if let Page::Settings(page, _) = &self.page {
            page.update(cx, |page, cx| page.show(Section::About, cx));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use barre_core::update::Version;
    use gpui::{Entity, TestAppContext, VisualTestContext};

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::{model, open};

    #[derive(Default)]
    struct Fake {
        looked: AtomicU32,
        cannot_install: bool,
    }

    impl Updater for Fake {
        fn check(&self) -> Result<Option<Version>, String> {
            self.looked.fetch_add(1, Ordering::Relaxed);
            Ok(Version::parse("9.1.0"))
        }

        fn install(&self) -> Result<(), String> {
            match self.cannot_install {
                true => Err("The disk is full.".into()),
                false => Ok(()),
            }
        }
    }

    fn with(fake: Arc<Fake>, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        shell.update(cx, |shell, _| shell.updates.updater = Some(fake));
        (shell, cx)
    }

    fn want(shell: &Entity<Shell>, on: bool, cx: &mut VisualTestContext) {
        shell.update(cx, |shell, cx| {
            let model = shell.model.clone();
            crate::settings::change(&model, cx, |settings| settings.check_updates = Some(on));
        });
        cx.run_until_parked();
    }

    fn pass(hours: u32, cx: &mut VisualTestContext) {
        for _ in 0..hours {
            cx.executor().advance_clock(HOUR);
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn it_looks_once_a_day_and_only_if_wanted(cx: &mut TestAppContext) {
        let fake = Arc::new(Fake::default());
        let (shell, cx) = with(fake.clone(), cx);
        let looked = || fake.looked.load(Ordering::Relaxed);
        pass(30, cx);
        want(&shell, false, cx);
        pass(30, cx);
        assert_eq!(looked(), 0);
        want(&shell, true, cx);
        assert_eq!(looked(), 1);
        pass(23, cx);
        // Any other setting that changes is no reason to look.
        want(&shell, true, cx);
        assert_eq!(looked(), 1);
        pass(1, cx);
        assert_eq!(looked(), 2);
        want(&shell, false, cx);
        pass(30, cx);
        assert_eq!(looked(), 2);
    }

    #[gpui::test]
    fn it_installs_only_after_a_click(cx: &mut TestAppContext) {
        let (shell, cx) = with(Arc::default(), cx);
        want(&shell, true, cx);
        let version = Version::parse("9.1.0").unwrap();
        let update = model(&shell, cx, |model| model.update.clone());
        assert_eq!(update, Update::Found(version));
        cx.dispatch_action(keys::ShowUpdate);
        cx.dispatch_action(keys::InstallUpdate);
        cx.run_until_parked();
        assert!(cx.windows().is_empty());
    }

    #[gpui::test]
    fn a_failed_update_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
        let fake = Fake {
            cannot_install: true,
            ..Fake::default()
        };
        let (shell, cx) = with(Arc::new(fake), cx);
        want(&shell, true, cx);
        cx.dispatch_action(keys::InstallUpdate);
        cx.run_until_parked();
        let update = model(&shell, cx, |model| model.update.clone());
        let reason = "The disk is full.".to_owned();
        let version = Version::parse("9.1.0").unwrap();
        assert_eq!(update, Update::NotInstalled(version, reason));
        shell.update(cx, |shell, _| {
            shell.updates.updater = Some(Arc::<Fake>::default())
        });
        cx.dispatch_action(keys::InstallUpdate);
        cx.run_until_parked();
        assert!(cx.windows().is_empty());
    }
}
