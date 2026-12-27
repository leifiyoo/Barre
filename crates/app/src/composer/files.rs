use barre_i18n::{t, tf};
use std::path::PathBuf;

use barre_core::mime::{DraftFile, safe_file_name};
use gpui::{
    AnyElement, AppContext, Context, FontWeight, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, PathPromptOptions, Role, StatefulInteractiveElement, Styled, StyledImage, div,
    img, px,
};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use super::{Composer, attach};
use crate::reader::{show_large, size_label};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, field, gliding, icon_button};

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
            prompt: Some(t("Attach").into()),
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
                        this.ask_thumbs(cx);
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
                let picture = match place.checked_sub(self.start.kept.len()) {
                    Some(new) => self.thumbs.get(new).and_then(|one| one.picture.clone()),
                    None => self.kept_pictures.get(place).cloned().flatten(),
                };
                let front = match picture {
                    Some(picture) => {
                        let (large, title) = (picture.clone(), name.clone());
                        let small = img(picture)
                            .size_full()
                            .rounded(px(8.0))
                            .object_fit(ObjectFit::Cover);
                        let small_view = div().id(("see-file", place));
                        by_keyboard(small_view, &look)
                            .role(Role::Button)
                            .aria_label(tf("Show {name} larger", &[("name", &name)]))
                            .debug_selector(move || format!("see-file-{place}"))
                            .size(look.size(40.0))
                            .flex_none()
                            .rounded(px(8.0))
                            .cursor_pointer()
                            .child(small)
                            .on_click(move |_, window, cx| {
                                show_large(title.clone(), large.clone(), None, window, cx);
                            })
                            .into_any_element()
                    }
                    None => Icon::new(IconName::File)
                        .size(look.size(16.0))
                        .flex_none()
                        .text_color(look.ink_secondary)
                        .into_any_element(),
                };
                let high = match self.thumbs.iter().any(|one| one.picture.is_some())
                    || self.kept_pictures.iter().any(Option::is_some)
                {
                    true => 48.0,
                    false => 32.0,
                };
                h_flex()
                    .id(("file", place))
                    .role(Role::ListItem)
                    .aria_label(format!("{name}, {}", size_label(size)))
                    .h(look.size(high))
                    .flex_none()
                    .gap_2()
                    .child(front)
                    .child(self.file_name(place, name, cx))
                    .child(
                        div()
                            .flex_none()
                            .text_color(look.ink_secondary)
                            .child(size_label(size)),
                    )
                    .child(
                        icon_button(("remove-file", place), IconName::Close, t("Remove"))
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
                .max_h(look.size(152.0))
                .gap_1()
                .text_size(look.text())
                .children(rows);
            gliding("files-glide", files)
        })
    }

    /// The name, or the field to change it.
    fn file_name(&self, place: usize, name: String, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        if let Some(renaming) = self.renaming.as_ref().filter(|one| one.place == place) {
            return div()
                .w(look.size(280.0))
                .child(field(&renaming.field, t("Name of the file"), cx))
                .into_any_element();
        }
        let label = div().id(("file-name", place));
        // No ring: without a ground of its own it would fill the name.
        label
            .tab_index(0)
            .focus_visible(|label| label.underline())
            .role(Role::Button)
            .aria_label(tf("Rename {name}", &[("name", &name)]))
            .debug_selector(move || format!("file-name-{place}"))
            .min_w_0()
            .truncate()
            .cursor_text()
            .font_weight(FontWeight::MEDIUM)
            .tooltip(|window, cx| Tooltip::new(t("Rename")).build(window, cx))
            .child(name)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.start_rename(place, window, cx);
            }))
            .into_any_element()
    }

    pub(super) fn remove_file(&mut self, place: usize) {
        self.renaming = None;
        self.files_changed = true;
        let kept = self.start.kept.len();
        if place < kept {
            self.start.kept.remove(place);
            if place < self.kept_pictures.len() {
                self.kept_pictures.remove(place);
            }
            self.start.mail.parts.remove(place);
        } else if place - kept < self.files.len() {
            self.files.remove(place - kept);
            if place - kept < self.thumbs.len() {
                self.thumbs.remove(place - kept);
            }
        }
    }
}
