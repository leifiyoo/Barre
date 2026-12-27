use barre_i18n::{t, tf, tn};
use std::path::PathBuf;

use barre_core::mime::{Attachment, Block, ImageRef, Risk, name_risk, safe_file_name};
use barre_core::protocol::{Command, MessageId, Opened};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{Icon, Sizable, WindowExt, h_flex, v_flex};

use super::ReaderPane;
use super::menu::Thing;
use super::previews::{self, Seen};
use crate::model::Design;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button, plain_button};

/// `240 KB`, in steps of 1024 like Windows.
pub fn size_label(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1023.5 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    let unit = UNITS.get(unit).copied().unwrap_or("TB");
    if value < 9.95 {
        format!("{value:.1} {unit}")
    } else {
        format!("{value:.0} {unit}")
    }
}

/// The parser looks at the content too, but the name decides what a double click
/// does, so either is enough.
pub(super) fn is_program(file: &Attachment) -> bool {
    file.risk == Risk::Executable || name_risk(&file.name) == Risk::Executable
}

/// A picture and a document are told apart before the name is read.
fn icon_of(mime: &str) -> IconName {
    match mime.starts_with("image/") {
        true => IconName::Image,
        false => IconName::File,
    }
}

/// The pictures of the mail that stand between its words.
fn parts_in(blocks: &[Block]) -> Vec<u32> {
    let mut parts = Vec::new();
    for block in blocks {
        match block {
            Block::Image(ImageRef::Inline { part }) => parts.push(*part),
            Block::Quote(inner) => parts.extend(parts_in(inner)),
            Block::List { items, .. } => {
                parts.extend(items.iter().flat_map(|item| parts_in(item)));
            }
            Block::Table(rows) => {
                parts.extend(rows.iter().flatten().flat_map(|cell| parts_in(cell)));
            }
            _ => {}
        }
    }
    parts
}

impl ReaderPane {
    pub(super) fn attachments(
        &self,
        opened: &Opened,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let id = self.model.read(cx).open?;
        let files = &opened.message.attachments;
        if files.is_empty() {
            return None;
        }
        let model = self.model.read(cx);
        // Pictures that stand in the text are not shown a second time.
        let in_text = match model.design {
            Design::None => parts_in(&opened.message.body),
            _ if model.as_text => parts_in(&opened.message.body),
            _ => Vec::new(),
        };
        let mut pictures = Vec::new();
        let mut documents = Vec::new();
        let mut others = Vec::new();
        for file in files {
            let seen = (!in_text.contains(&file.part) && !is_program(file))
                .then(|| previews::seen(model, file));
            match seen.flatten() {
                Some(Seen::Picture(picture)) => pictures.push((file, picture)),
                Some(Seen::Pages(pages, count)) if !pages.is_empty() => {
                    documents.push((file, pages, count));
                }
                Some(Seen::Refused(reason)) => others.push((file, Some(reason))),
                _ => others.push((file, None)),
            }
        }
        let listed = pictures
            .iter()
            .map(|(file, _)| *file)
            .chain(documents.iter().map(|(file, ..)| *file))
            .chain(others.iter().map(|(file, _)| *file));
        let listed: Vec<Attachment> = listed.cloned().collect();
        let save_all = (listed.len() > 1).then(|| {
            let button = plain_button("save-all", t("Save all"))
                .debug_selector(|| "save-all".into())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.save_all(id, &listed, window, cx);
                }));
            h_flex().child(button)
        });
        let tiles = pictures.len() > 1;
        let shown: Vec<_> = pictures
            .into_iter()
            .map(|(file, picture)| {
                v_flex()
                    .min_w_0()
                    .gap_1()
                    .child(self.picture(id, file, &picture, tiles, cx))
                    .child(self.attachment(id, file, None, cx))
            })
            .collect();
        let shown = (!shown.is_empty()).then(|| {
            div()
                .w_full()
                .grid()
                .grid_cols(if tiles { 2 } else { 1 })
                .gap_4()
                .children(shown)
        });
        let documents: Vec<_> = documents
            .into_iter()
            .map(|(file, pages, count)| {
                let note = (count > 1).then(|| tn(count as usize, "{n} page", "{n} pages"));
                v_flex()
                    .w_full()
                    .gap_2()
                    .child(self.attachment(id, file, note, cx))
                    .child(self.pages(id, file, &pages, count, cx))
            })
            .collect();
        let others: Vec<_> = others
            .into_iter()
            .map(|(file, note)| self.attachment(id, file, note, cx))
            .collect();
        let others = (!others.is_empty()).then(|| {
            h_flex()
                .w_full()
                .flex_wrap()
                .gap_x_2()
                .gap_y_1()
                .children(others)
        });
        Some(
            v_flex()
                .w_full()
                .pt_2()
                .gap_6()
                .children(others)
                .children(shown)
                .children(documents)
                .children(save_all),
        )
    }

    fn attachment(
        &self,
        id: MessageId,
        file: &Attachment,
        note: Option<String>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let look = *cx.look();
        let risky = is_program(file);
        let (icon, color) = if risky {
            (IconName::Warning, look.negative)
        } else {
            (icon_of(&file.mime), look.ink_secondary)
        };
        let detail = if risky {
            tf("Program, {size}", &[("size", &size_label(file.size))])
        } else {
            size_label(file.size)
        };
        let detail = match note {
            Some(note) => format!("{detail}, {note}"),
            None => detail,
        };
        let name = safe_file_name(&file.name);
        let (clicked, part) = (file.clone(), file.part);
        let opened = clicked.clone();
        let (pointed, thing) = (self.pointed.clone(), Thing::File(file.clone()));
        by_keyboard(h_flex().id(("attachment", u64::from(part))), &look)
            .role(Role::Button)
            .aria_label(match risky {
                true => tf(
                    "Save {name}, {detail}",
                    &[("name", &name), ("detail", &detail)],
                ),
                false => tf(
                    "Open {name}, {detail}",
                    &[("name", &name), ("detail", &detail)],
                ),
            })
            .cursor_pointer()
            .hover(|row| row.bg(look.hover))
            .on_click(cx.listener(move |this, _, window, cx| {
                if risky {
                    this.save(id, &opened, window, cx);
                } else {
                    this.open_file(id, part, cx);
                }
            }))
            .on_hover(move |over, _, _| pointed.hover(&thing, *over))
            .max_w_full()
            // The name starts where the text starts.
            .ml(px(-8.0))
            .h(look.size(32.0))
            .pl_2()
            .pr_1()
            .gap_2()
            .rounded(px(8.0))
            .text_size(look.text())
            .child(
                Icon::new(icon)
                    .size(look.size(16.0))
                    .flex_none()
                    .text_color(color),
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
                    .child(detail),
            )
            .child(
                icon_button(
                    ("save", u64::from(file.part)),
                    IconName::Download,
                    t("Save"),
                )
                .small()
                .text_color(look.ink_secondary)
                .on_click(cx.listener(move |this, _, window, cx| {
                    // Else the row would open it as well.
                    cx.stop_propagation();
                    this.save(id, &clicked, window, cx);
                })),
            )
    }

    /// Asks where to put the file. A program needs a second yes first.
    pub(super) fn save(
        &mut self,
        id: MessageId,
        file: &Attachment,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !is_program(file) {
            return self.choose_place(id, file.part, safe_file_name(&file.name), cx);
        }
        let (part, name) = (file.part, safe_file_name(&file.name));
        let this = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |dialog, _, _| {
            let (this, name) = (this.clone(), name.clone());
            dialog
                .confirm()
                .title(tf("Save {name}?", &[("name", &name)]))
                .description(t(
                    "Opening this kind of file can run a program. Save it only if you expected it.",
                ))
                .ok_text(t("Save"))
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |_, _, cx| {
                    // Fails only when the window is gone.
                    let _ = this.update(cx, |this, cx| {
                        this.choose_place(id, part, name.clone(), cx);
                    });
                    true
                })
        });
    }

    fn choose_place(&mut self, id: MessageId, part: u32, name: String, cx: &mut Context<Self>) {
        let folder =
            std::env::home_dir().map_or_else(PathBuf::new, |home| home.join(t("Downloads")));
        let choice = cx.prompt_for_new_path(&folder, Some(&name));
        self.saving = Some(cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(to))) = choice.await {
                // Fails only when the window is gone.
                let _ = this.update(cx, |this, cx| {
                    let command = Command::SaveAttachment { id, part, to };
                    this.model.read(cx).send(command);
                });
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_on_disk_makes_a_file_a_program() {
        let file = |name: &str, risk| Attachment {
            part: 2,
            name: name.into(),
            mime: "text/plain".into(),
            size: 1,
            risk,
        };
        assert!(is_program(&file("a.txt:b.exe", Risk::Normal)));
        assert!(is_program(&file("a.txt", Risk::Executable)));
        assert!(!is_program(&file("a.txt", Risk::Normal)));
    }

    #[test]
    fn sizes_read_like_in_the_explorer() {
        for (bytes, label) in [
            (0, "0 B"),
            (1023, "1023 B"),
            (1024, "1.0 KB"),
            (245_760, "240 KB"),
            (1_887_436, "1.8 MB"),
            (1_048_575, "1.0 MB"),
            (5 << 30, "5.0 GB"),
            (u64::MAX, "16777216 TB"),
        ] {
            assert_eq!(size_label(bytes), label);
        }
    }
}
