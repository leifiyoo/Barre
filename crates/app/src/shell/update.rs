//! When Barre looks for a newer version, gets it, and how it makes way for it.

mod card;
#[cfg(test)]
mod tests;

use std::sync::Arc;
use std::time::Duration;

use barre_core::update::Version;
use gpui::{AppContext, Context, Task, Window};

use super::Shell;
use super::pages::Page;
use crate::args::Args;
use crate::keys;
use crate::settings::Section;
use crate::updates::{self, Invented, Newer, Update, Updater};

/// How often Barre sees whether it is time to look. The computer may have slept.
const HOUR: Duration = Duration::from_secs(60 * 60);
/// How many of them pass between two looks while Barre runs.
const EVERY: u32 = 4;

pub struct Updates {
    /// `None` only if the version of this build cannot be read.
    updater: Option<Arc<dyn Updater>>,
    /// Since the last look.
    hours: u32,
    /// The user wants to hear of this one later.
    later: Option<String>,
    /// Looks for a version or gets it. One of both at a time.
    work: Option<Task<()>>,
    /// Looks at the start and then every few hours.
    _clock: Task<()>,
}

impl Updates {
    pub fn new(args: &Args, cx: &mut Context<Shell>) -> Self {
        let updater = match args.demo || cfg!(test) {
            true => Some(Box::new(Invented(args.state)) as Box<dyn Updater>),
            false => updates::from_the_web(),
        };
        let clock = cx.spawn(async move |this, cx| {
            // Fails when the window is gone.
            let mut open = this.update(cx, |this, cx| this.look_for_update(cx));
            while open.is_ok() {
                cx.background_executor().timer(HOUR).await;
                open = this.update(cx, |this, cx| {
                    this.report_statistics(cx);
                    this.updates.hours += 1;
                    if this.updates.hours >= EVERY {
                        this.look_for_update(cx);
                    }
                });
            }
        });
        Self {
            updater: updater.map(Arc::from),
            hours: 0,
            later: None,
            work: None,
            _clock: clock,
        }
    }
}

impl Shell {
    /// Looks without a word: what is shown changes only if something is found.
    pub(super) fn look_for_update(&mut self, cx: &mut Context<Self>) {
        let Some(updater) = self.updates.updater.clone() else {
            return;
        };
        if self.model.read(cx).update.busy() {
            return;
        }
        self.updates.hours = 0;
        let found = cx.background_spawn(async move { updater.check() });
        self.updates.work = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| this.on_looked(found, cx));
        }));
    }

    /// The button and the menu. It says what it does and how it went.
    pub(super) fn on_check_for_updates(
        &mut self,
        _: &keys::CheckForUpdates,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.on_show_update(&keys::ShowUpdate, window, cx);
        let update = &self.model.read(cx).update;
        if self.updates.updater.is_none() || update.busy() {
            return;
        }
        // Asked for, so it is worth a word again.
        self.updates.later = None;
        if update.waiting().is_none() {
            self.show_update(Update::Checking, cx);
        }
        self.look_for_update(cx);
    }

    fn on_looked(&mut self, found: Result<Option<Newer>, String>, cx: &mut Context<Self>) {
        let shown = self.model.read(cx).update.clone();
        match found {
            Ok(Some(Newer::Install(version))) if shown.ready() == Some(version) => {}
            Ok(Some(Newer::Install(version))) => self.download_update(version, cx),
            Ok(Some(Newer::ByHand(tag))) => self.show_update(Update::Out(tag), cx),
            Ok(None) => self.show_update(Update::Current, cx),
            Err(reason) => {
                // Offline for a moment, such as after waking up.
                self.updates.hours = EVERY - 1;
                if shown.waiting().is_none() {
                    self.show_update(Update::Failed(reason), cx);
                }
            }
        }
    }

    fn download_update(&mut self, version: Version, cx: &mut Context<Self>) {
        let Some(updater) = self.updates.updater.clone() else {
            return;
        };
        self.show_update(Update::Downloading(version), cx);
        let got = cx.background_spawn(async move { updater.download() });
        self.updates.work = Some(cx.spawn(async move |this, cx| {
            let got = got.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                let update = match got {
                    Ok(()) => Update::Ready(version),
                    Err(reason) => {
                        this.updates.hours = EVERY - 1;
                        Update::Failed(reason)
                    }
                };
                this.show_update(update, cx);
            });
        }));
    }

    fn show_update(&mut self, update: Update, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.update = update;
            cx.notify();
        });
        cx.notify();
    }

    /// Barre ends and the new one starts. What is being written is kept as a draft.
    pub(super) fn on_install_update(
        &mut self,
        _: &keys::InstallUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let version = match &self.model.read(cx).update {
            Update::Ready(version) | Update::NotInstalled(version, _) => *version,
            _ => return,
        };
        let Some(updater) = self.updates.updater.clone() else {
            return;
        };
        self.show_update(Update::Installing(version), cx);
        let started = cx.background_spawn(async move { updater.restart() });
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

    /// Barre ends. A version that waits, or a newer one, goes in without it.
    pub(super) fn update_on_the_way_out(&mut self, cx: &mut Context<Self>) {
        // Installing already: the new Barre is on its way.
        if matches!(self.model.read(cx).update, Update::Installing(_)) {
            return;
        }
        if let Some(updater) = &self.updates.updater {
            updater.when_quitting();
        }
    }

    pub(super) fn on_show_update(
        &mut self,
        _: &keys::ShowUpdate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.go_to_settings(Section::About, window, cx);
        if let Page::Settings(page, _) = &self.page {
            page.update(cx, |page, cx| page.show(Section::About, cx));
        }
    }
}
