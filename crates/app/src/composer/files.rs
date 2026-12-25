use std::path::PathBuf;

use barre_core::mime::{DraftFile, safe_file_name};
use gpui::{
    AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Role, StatefulInteractiveElement, Styled, div,
};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use super::{Composer, attach};
use crate::reader::size_label;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{gliding, icon_button};

impl Composer {
    /// Asks which files to attach.
    pub(super) fn choose_files(&mut self, cx: &mut Context<Self>) {
        if self.choosing.is_some() {
            return;
        }
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        self.choosing = Some(cx.spawn(async move |this, cx| {
            let chosen = choice.await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| {
                this.choosing = None;
                if let Ok(Ok(Some(paths))) = chosen {
                    this.attach(paths, cx);
                }
            });
        }));
    }

    pub(super) fn attach(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.attach_from(move |used| attach::read_files(&paths, used), cx);
    }

    /// Reads files, one choice after the other, so that none stops another and
    /// each knows how much room is left.
    pub(super) fn attach_from(
        &mut self,
        files: impl FnOnce(u64) -> Result<Vec<DraftFile>, String> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        self.reading += 1;
        let before = self.reads.take();
        self.reads = Some(cx.spawn(async move |this, cx| {
            if let Some(before) = before {
                before.await;
            }
            // Fails only when the composer is gone.
            let Ok(used) = this.read_with(cx, |this, _| this.used()) else {
                return;
            };
            let read = cx.background_spawn(async move { files(used) }).await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| {
                this.reading -= 1;
                match read {
                    Ok(files) => {
                        this.files_changed = true;
                        this.files.extend(files);
                        this.save_soon(cx);
                        this.error = None;
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            });
        }));
    }

    /// The size of all files so far.
    fn used(&self) -> u64 {
        let own = self.files.iter().map(|file| file.bytes.len() as u64);
        let kept = self.start.kept.iter().map(|file| file.size);
        own.chain(kept).fold(0, u64::saturating_add)
    }

    /// The attached files. Those of a stored message come first.
    pub(super) fn file_rows(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let kept = self.start.kept.iter().map(|file| (&file.name, file.size));
        let new = self
            .files
            .iter()
            .map(|file| (&file.name, file.bytes.len() as u64));
        let rows: Vec<_> = kept
            .chain(new)
            .enumerate()
            .map(|(place, (name, size))| {
                let name = safe_file_name(name);
                h_flex()
                    .id(("file", place))
                    .role(Role::ListItem)
                    .aria_label(format!("{name}, {}", size_label(size)))
                    .h(look.size(32.0))
                    .gap_2()
                    .child(
                        Icon::new(IconName::File)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(look.ink_secondary),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_color(look.ink_secondary)
                            .child(size_label(size)),
                    )
                    .child(
                        icon_button(("remove-file", place), IconName::Close, "Remove")
                            .small()
                            .text_color(look.ink_secondary)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_file(place);
                                this.save_soon(cx);
                                cx.notify();
                            })),
                    )
            })
            .collect();
        (!rows.is_empty()).then(|| {
            let files = v_flex()
                .id("files")
                .max_h(look.size(120.0))
                .gap_1()
                .text_size(look.text())
                .children(rows);
            gliding("files-glide", files)
        })
    }

    pub(super) fn remove_file(&mut self, place: usize) {
        self.files_changed = true;
        let kept = self.start.kept.len();
        if place < kept {
            self.start.kept.remove(place);
            self.start.mail.parts.remove(place);
        } else if place - kept < self.files.len() {
            self.files.remove(place - kept);
        }
    }
}
