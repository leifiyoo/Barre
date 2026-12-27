//! Saves the whole open mail as an `.eml` file.

use barre_i18n::t;
use std::path::PathBuf;

use barre_core::mime::safe_file_name;
use barre_core::protocol::{Command, MessageId};
use gpui::Context;

use super::ReaderPane;

/// Longer names fail on some disks.
const LONGEST: usize = 80;

/// The subject makes the name. `safe_file_name` drops what Windows cannot keep.
fn file_name(subject: &str) -> String {
    let short: String = subject.chars().take(LONGEST).collect();
    let short = short.replace(['/', '\\', ':'], " ");
    match short.trim() {
        "" => "Mail.eml".into(),
        short => safe_file_name(&format!("{short}.eml")),
    }
}

impl ReaderPane {
    pub(super) fn save_mail(&mut self, id: MessageId, cx: &mut Context<Self>) {
        let opened = self.model.read(cx).opened.as_ref();
        let subject = opened.map(|opened| opened.message.headers.subject.clone());
        let name = file_name(&subject.unwrap_or_default());
        let folder =
            std::env::home_dir().map_or_else(PathBuf::new, |home| home.join(t("Downloads")));
        let choice = cx.prompt_for_new_path(&folder, Some(&name));
        self.saving = Some(cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(to))) = choice.await {
                // Fails only when the window is gone.
                let _ = this.update(cx, |this, cx| {
                    this.model.read(cx).send(Command::SaveMail { id, to });
                });
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_subject_names_the_file() {
        assert_eq!(file_name("Re: a/b"), "Re  a b.eml");
        assert_eq!(file_name("  "), "Mail.eml");
        assert!(file_name(&"x".repeat(500)).len() <= LONGEST + 4);
    }
}
