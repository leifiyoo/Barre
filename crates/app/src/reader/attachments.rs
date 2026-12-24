use std::path::PathBuf;

use barre_core::mime::{Attachment, Risk, name_risk, safe_file_name};
use barre_core::protocol::{Command, MessageId, Opened};
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{Icon, Sizable, WindowExt, h_flex};

use super::ReaderPane;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{by_keyboard, icon_button};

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
fn is_program(file: &Attachment) -> bool {
    file.risk == Risk::Executable || name_risk(&file.name) == Risk::Executable
}

/// A picture and a document are told apart before the name is read.
fn icon_of(mime: &str) -> IconName {
    match mime.starts_with("image/") {
        true => IconName::Image,
        false => IconName::File,
    }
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
        let rows: Vec<_> = files
            .iter()
            .map(|file| self.attachment(id, file, cx))
            .collect();
        Some(
            h_flex()
                .w_full()
                .flex_wrap()
                // The names start where the text starts.
                .mx(px(-8.0))
                .gap_x_2()
                .gap_y_1()
                .children(rows),
        )
    }

    fn attachment(
        &self,
        id: MessageId,
        file: &Attachment,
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
            format!("Program, {}", size_label(file.size))
        } else {
            size_label(file.size)
        };
        let name = safe_file_name(&file.name);
        let (clicked, part) = (file.clone(), file.part);
        let opened = clicked.clone();
        by_keyboard(h_flex().id(("attachment", u64::from(part))), &look)
            .role(Role::Button)
            .aria_label(match risky {
                true => format!("Save {name}, {detail}"),
                false => format!("Open {name}, {detail}"),
            })
            .cursor_pointer()
            .hover(|row| row.bg(look.hover))
            .on_click(cx.listener(move |this, _, window, cx| {
                if risky {
                    this.save(id, &opened, window, cx);
                } else {
                    let open = Command::OpenAttachment { id, part };
                    this.model.read(cx).send(open);
                }
            }))
            .max_w_full()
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
                icon_button(("save", u64::from(file.part)), IconName::Download, "Save")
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
    fn save(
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
                .title(format!("Save {name}?"))
                .description(
                    "Opening this kind of file can run a program. Save it only if you expected it.",
                )
                .ok_text("Save")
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
        let folder = std::env::home_dir().map_or_else(PathBuf::new, |home| home.join("Downloads"));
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
