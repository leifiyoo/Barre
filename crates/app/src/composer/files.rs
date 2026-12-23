use std::path::PathBuf;

use barre_core::mime::safe_file_name;
use gpui::{
    AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    PathPromptOptions, Role, StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use super::{Composer, attach};
use crate::reader::size_label;
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

impl Composer {
    /// Asks which files to attach.
    pub(super) fn choose_files(&mut self, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Attach".into()),
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = choice.await {
                // Fails only when the composer is gone.
                let _ = this.update(cx, |this, cx| this.attach(paths, cx));
            }
        }));
    }

    pub(super) fn attach(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        let own = self.files.iter().map(|file| file.bytes.len() as u64);
        let kept = self.start.kept.iter().map(|file| file.size);
        let used = own.chain(kept).fold(0, u64::saturating_add);
        self.task = Some(cx.spawn(async move |this, cx| {
            let read = cx
                .background_spawn(async move { attach::read_files(&paths, used) })
                .await;
            // Fails only when the composer is gone.
            let _ = this.update(cx, |this, cx| {
                match read {
                    Ok(files) => {
                        this.files.extend(files);
                        this.error = None;
                    }
                    Err(error) => this.error = Some(error),
                }
                cx.notify();
            });
        }));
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
                    .h(look.size(36.0))
                    .pl_3()
                    .pr_1p5()
                    .gap_2()
                    .rounded(px(12.0))
                    .bg(look.sidebar)
                    .child(
                        Icon::new(IconName::File)
                            .size(look.size(16.0))
                            .flex_none()
                            .text_color(look.ink_secondary),
                    )
                    .child(
                        div()
                            .flex_1()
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
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.remove_file(place);
                                cx.notify();
                            })),
                    )
            })
            .collect();
        (!rows.is_empty()).then(|| {
            v_flex()
                .id("files")
                .max_h(look.size(120.0))
                .overflow_y_scroll()
                .gap_1()
                .text_size(look.text())
                .children(rows)
        })
    }

    pub(super) fn remove_file(&mut self, place: usize) {
        let kept = self.start.kept.len();
        if place < kept {
            self.start.kept.remove(place);
            self.start.mail.parts.remove(place);
        } else if place - kept < self.files.len() {
            self.files.remove(place - kept);
        }
    }
}
