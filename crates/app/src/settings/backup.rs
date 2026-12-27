//! Takes the settings to another computer, in a file.

use barre_i18n::{key, t, tf, tn, translate};
use std::io::Read;
use std::path::{Path, PathBuf};

use barre_core::backup::{LARGEST_BACKUP, Loaded, load, save};
use barre_core::protocol::Command;
use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, PathPromptOptions, Styled, div,
};
use gpui_component::{h_flex, v_flex};

use super::SettingsPane;
use super::page::{change, row_with_note};
use crate::theme::ActiveLook;
use crate::ui::plain_button;

const NOTE: &str = key("Filters, snippets, signatures and settings. No passwords, no mail.");
const SAVED: &str = key("Saved. On the other computer, add your accounts, then load this file.");
const NOT_SAVED: &str = key("The file could not be written.");
const NOT_READ: &str = key("The file could not be read.");

/// One sentence about what loading did.
fn told(loaded: &Loaded) -> String {
    let mut text = t("Loaded.").to_owned();
    if !loaded.missing.is_empty() {
        let missing = loaded.missing.join(", ");
        text.push_str(&tf(
            " Add {missing}, then load the file again.",
            &[("missing", &missing)],
        ));
    }
    match loaded.lost_filters {
        0 => {}
        1 => text.push_str(t(" One filter was left out, its folder is not here.")),
        more => text.push_str(&tn(
            more,
            " {n} filter was left out, its folder is not here.",
            " {n} filters were left out, their folders are not here.",
        )),
    }
    text
}

fn read(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    // One more than allowed tells that the file is too large.
    let most = u64::try_from(LARGEST_BACKUP).ok()? + 1;
    let file = std::fs::File::open(path).ok()?;
    file.take(most).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

impl SettingsPane {
    fn say(&mut self, note: String, cx: &mut Context<Self>) {
        self.backup_note = Some(note);
        cx.notify();
    }

    pub(super) fn save_settings(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let file = match save(&model.settings, &model.accounts, &model.folders) {
            Ok(file) => file,
            Err(error) => return self.say(translate(error).into_owned(), cx),
        };
        let folder = std::env::home_dir().map_or_else(PathBuf::new, |home| home.join("Documents"));
        let choice = cx.prompt_for_new_path(&folder, Some("Barre settings.json"));
        self.backup = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(to))) = choice.await else {
                return;
            };
            let written = cx.background_spawn(async move { std::fs::write(to, file) });
            let note = match written.await {
                Ok(()) => t(SAVED),
                Err(_) => t(NOT_SAVED),
            };
            // Fails only when the page is gone.
            let _ = this.update(cx, |this, cx| this.say(note.into(), cx));
        }));
    }

    pub(super) fn load_settings(&mut self, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t("Load").into()),
        });
        self.backup = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = choice.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let bytes = cx.background_spawn(async move { read(&path) }).await;
            // Fails only when the page is gone.
            let _ = this.update(cx, |this, cx| this.take_over(bytes, cx));
        }));
    }

    pub(super) fn take_over(&mut self, bytes: Option<Vec<u8>>, cx: &mut Context<Self>) {
        let Some(bytes) = bytes else {
            return self.say(t(NOT_READ).into(), cx);
        };
        let model = self.model.read(cx);
        let loaded = load(&bytes, &model.settings, &model.accounts, &model.folders);
        let loaded = match loaded {
            Ok(loaded) => loaded,
            Err(error) => return self.say(translate(error).into_owned(), cx),
        };
        let note = told(&loaded);
        for account in loaded.accounts {
            self.model.read(cx).send(Command::UpdateAccount(account));
        }
        let settings = loaded.settings;
        change(&self.model, cx, |now| *now = settings);
        // The forms show what was there before.
        self.snippets = None;
        self.filters = None;
        self.say(note, cx);
    }

    pub(super) fn backup_part(&self, cx: &mut Context<Self>) -> AnyElement {
        let save = plain_button("save-settings", t("Save…"))
            .on_click(cx.listener(|this, _, _, cx| this.save_settings(cx)));
        let load = plain_button("load-settings", t("Load…"))
            .on_click(cx.listener(|this, _, _, cx| this.load_settings(cx)));
        let buttons = h_flex().gap_2().child(save).child(load);
        let note = self.backup_note.clone().map(|note| {
            let color = cx.look().ink_secondary;
            div().pb_2().text_color(color).child(note)
        });
        v_flex()
            .w_full()
            .child(row_with_note(t("Settings file"), t(NOTE), buttons, cx))
            .children(note)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::settings::Section;
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_loaded_file_changes_settings_and_accounts(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let pane = cx.new(|cx| SettingsPane::new(model.clone(), Section::About, cx));
        let file = cx.update(|_, cx| {
            let model = model.read(cx);
            let mut settings = model.settings.clone();
            settings.blocked_senders.push("bad@example.com".into());
            let mut accounts = model.accounts.clone();
            accounts[0].signature = "From the old PC".into();
            save(&settings, &accounts, &HashMap::new()).unwrap()
        });
        pane.update(cx, |pane, cx| pane.take_over(Some(file.into_bytes()), cx));
        cx.run_until_parked();
        model.read_with(cx, |model, _| {
            assert!(
                model
                    .settings
                    .blocked_senders
                    .contains(&"bad@example.com".to_owned())
            );
            assert_eq!(model.accounts[0].signature, "From the old PC");
        });
        pane.read_with(cx, |pane, _| {
            assert_eq!(pane.backup_note.as_deref(), Some("Loaded."))
        });
        pane.update(cx, |pane, cx| pane.take_over(Some(b"x".to_vec()), cx));
        pane.read_with(cx, |pane, _| {
            assert!(
                pane.backup_note
                    .as_deref()
                    .is_some_and(|note| note.contains("not a settings"))
            );
        });
    }
}
