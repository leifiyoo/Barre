//! All files of a message into one folder, with one click.

use barre_core::mime::{Attachment, safe_file_name};
use barre_core::protocol::{Command, MessageId};
use barre_i18n::{t, tf, tn};
use gpui::{Context, PathPromptOptions, Window};
use gpui_component::WindowExt;
use gpui_component::button::ButtonVariant;

use super::ReaderPane;
use super::attachments::is_program;

impl ReaderPane {
    /// Programs among them need a second yes first, as when saved one by one.
    pub(super) fn save_all(
        &mut self,
        id: MessageId,
        files: &[Attachment],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let parts: Vec<u32> = files.iter().map(|file| file.part).collect();
        let programs: Vec<_> = files
            .iter()
            .filter(|file| is_program(file))
            .map(|file| safe_file_name(&file.name))
            .collect();
        if programs.is_empty() {
            return self.choose_folder(id, parts, cx);
        }
        let question = tn(parts.len(), "Save {n} file?", "Save all {n} files?");
        let warning = tf(
            "Opening {names} can run a program. Save only if you expected it.",
            &[("names", &programs.join(", "))],
        );
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let (this, parts) = (this.clone(), parts.clone());
            dialog
                .confirm()
                .title(question.clone())
                .description(warning.clone())
                .ok_text(t("Save"))
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, _, cx| {
                    // Fails only when the window is gone.
                    let _ = this.update(cx, |this, cx| {
                        this.choose_folder(id, parts.clone(), cx);
                    });
                    true
                })
        });
    }

    fn choose_folder(&mut self, id: MessageId, parts: Vec<u32>, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t("Save here").into()),
        });
        self.saving = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(chosen))) = choice.await else {
                return;
            };
            let Some(folder) = chosen.into_iter().next() else {
                return;
            };
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                let command = Command::SaveAttachments { id, parts, folder };
                this.model.read(cx).send(command);
            });
        }));
    }
}
