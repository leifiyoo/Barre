//! Prints the open message on Windows, or saves it as a PDF whose text is text.

use barre_i18n::{t, tf, translate};
use std::path::PathBuf;
use std::sync::Arc;

use barre_core::mime::{Address, Bitmap, ROOM, Slice, from_blocks, safe_file_name, sheets};
use barre_core::protocol::{Command, Opened, Paper, Printed, Printing, Saving};
#[cfg(windows)]
use barre_platform::print::{Part, Picture, print};
use gpui::{AppContext, Context, Window};
use gpui_component::WindowExt;
use jiff::tz::TimeZone;
#[cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::ReaderPane;
use super::print_preview::{draw, show};
use crate::list::{long_date, one_line};
use crate::model::Design;

/// More names do not say more.
const MOST_NAMES: usize = 20;

/// Each with the address: the name alone can say anything.
fn people(all: &[Address]) -> String {
    let mut names: Vec<_> = all
        .iter()
        .take(MOST_NAMES)
        .map(|one| match &one.name {
            Some(name) => format!("{} <{}>", one_line(name), one_line(&one.email)),
            None => one_line(&one.email),
        })
        .collect();
    if all.len() > MOST_NAMES {
        names.push(tf(
            "{n} more",
            &[("n", &(all.len() - MOST_NAMES).to_string())],
        ));
    }
    names.join(", ")
}

fn head(opened: &Opened) -> Vec<(String, String)> {
    let headers = &opened.message.headers;
    let date = headers
        .date
        .map(|date| long_date(date, &TimeZone::system()));
    let subject = match headers.subject.trim() {
        "" => t("(No subject)").into(),
        subject => one_line(subject),
    };
    let lines = [
        ("", subject),
        (t("From"), people(&headers.from)),
        (t("To"), people(&headers.to)),
        (t("Cc"), people(&headers.cc)),
        (t("Date"), date.unwrap_or_default()),
    ];
    let lines = lines.into_iter().filter(|(_, value)| !value.is_empty());
    lines.map(|(label, value)| (label.into(), value)).collect()
}

/// The sheets that are wanted, cut like the preview cuts them, and how wide one is.
fn chosen(pictures: &[Bitmap], left_out: &[usize]) -> (u32, Vec<Vec<Slice>>) {
    let width = pictures.first().map_or(1, |one| one.width.max(1));
    let height = (u64::from(width) * u64::from(ROOM.1) / u64::from(ROOM.0)) as u32;
    let all = sheets(pictures, width, height).into_iter().enumerate();
    let wanted = all.filter(|(page, _)| !left_out.contains(page));
    (width, wanted.map(|(_, sheet)| sheet).collect())
}

/// Blocks until the dialog is closed. The error is a sentence.
#[cfg(windows)]
fn put_on_paper(
    window: isize,
    name: &str,
    pictures: &[Bitmap],
    left_out: &[usize],
) -> Result<(), String> {
    let all: Vec<_> = pictures
        .iter()
        .map(|one| Picture {
            width: one.width,
            rgba: &one.rgba,
        })
        .collect();
    let lay_out = |width, height| {
        let sheets = sheets(pictures, width, height).into_iter();
        let part = |slice: Slice| Part {
            picture: slice.picture,
            from: slice.from,
            rows: slice.rows,
            top: slice.top,
            height: slice.height,
        };
        sheets
            .enumerate()
            .filter(|(page, _)| !left_out.contains(page))
            .map(|(_, sheet)| sheet.into_iter().map(part).collect())
            .collect()
    };
    let done = print(window, name, &all, ROOM, lay_out);
    done.map(|_| ()).map_err(|error| error.to_string())
}

impl ReaderPane {
    /// Draws the mail as it will be printed and shows that first.
    pub fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // One preview or dialog at a time.
        if self.printing.is_some() || window.has_active_dialog(cx) {
            return;
        }
        let model = self.model.read(cx);
        let (Some(id), Some(opened)) = (model.open, model.opened.clone()) else {
            return;
        };
        let head = head(&opened);
        let name = head.first().map(|(_, subject)| subject.clone());
        let (done, answer) = async_channel::bounded(1);
        model.send(Command::Print(Printing {
            id,
            head,
            // The same blocks as the text view, not a separate MIME alternative.
            text: from_blocks(&opened.message.body),
            designed: !matches!(model.design, Design::None) && !model.as_text,
            done,
        }));
        self.printing = Some(cx.spawn_in(window, async move |this, cx| {
            // Closed without an answer if another message was opened.
            let drawn = match answer.recv().await.ok() {
                Some(Ok(Printed { pictures, paper })) => {
                    let sheets = cx.background_spawn(async move { draw(pictures, paper) });
                    Ok(sheets.await)
                }
                Some(Err(sentence)) => Err(sentence),
                None => return,
            };
            // Fails only when the window is gone.
            let _ = this.update_in(cx, |this, window, cx| {
                this.printing = None;
                match drawn {
                    // Not over a lock screen or another question.
                    Ok(drawn) => {
                        if this.model.read(cx).open == Some(id) && !window.has_active_dialog(cx) {
                            show(
                                drawn,
                                name.unwrap_or_default(),
                                cx.weak_entity(),
                                window,
                                cx,
                            );
                        }
                    }
                    Err(sentence) => this.print_failed(sentence, cx),
                }
            });
        }));
    }

    /// Asks where to, has the PDF written and opens it.
    pub(super) fn save_pdf(
        &mut self,
        name: &str,
        paper: Arc<Paper>,
        pictures: &[Bitmap],
        left_out: &[usize],
        cx: &mut Context<Self>,
    ) {
        if self.printing.is_some() {
            return;
        }
        let (width, sheets) = chosen(pictures, left_out);
        let folder = std::env::home_dir().map_or_else(PathBuf::new, |home| home.join("Downloads"));
        let choice = cx.prompt_for_new_path(&folder, Some(&pdf_name(name)));
        self.printing = Some(cx.spawn(async move |this, cx| {
            let to = match choice.await {
                Ok(Ok(Some(to))) => to,
                _ => {
                    // Fails only when the window is gone.
                    let _ = this.update(cx, |this, _| this.printing = None);
                    return;
                }
            };
            let (done, made) = async_channel::bounded(1);
            let sent = this.update(cx, |this, cx| {
                this.model.read(cx).send(Command::SavePdf(Saving {
                    paper,
                    width,
                    sheets,
                    done,
                }));
            });
            if sent.is_err() {
                return;
            }
            // Closed without an answer if Barre was locked.
            let written = match made.recv().await.ok() {
                Some(Ok(file)) => {
                    let path = to.clone();
                    let write = cx.background_spawn(async move { std::fs::write(path, file) });
                    write
                        .await
                        .map_err(|_| t("The PDF could not be saved there.").to_owned())
                }
                Some(Err(sentence)) => Err(sentence),
                None => return,
            };
            let _ = this.update(cx, |this, cx| {
                this.printing = None;
                match written {
                    Ok(()) => cx.open_with_system(&to),
                    Err(sentence) => this.print_failed(sentence, cx),
                }
            });
        }));
    }

    /// The print dialog of Windows, of what the preview showed.
    #[cfg(windows)]
    pub(super) fn send_to_printer(
        &mut self,
        name: String,
        pictures: Arc<Vec<Bitmap>>,
        left_out: Vec<usize>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.printing.is_some() {
            return;
        }
        let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
        // No test window has a handle.
        let Ok(RawWindowHandle::Win32(handle)) = handle else {
            return;
        };
        let owner = handle.hwnd.get();
        let (done, printed) = async_channel::bounded(1);
        // The dialog runs a loop of its own, which needs its own thread.
        let thread = std::thread::Builder::new().name("print".into());
        let started = thread.spawn(move || {
            // Fails only when nobody waits any more.
            let _ = done.try_send(put_on_paper(owner, &name, &pictures, &left_out));
        });
        if started.is_err() {
            return self.print_failed(t("Printing could not start.").into(), cx);
        }
        self.printing = Some(cx.spawn(async move |this, cx| {
            let printed = printed.recv().await.unwrap_or(Ok(()));
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.printing = None;
                if let Err(sentence) = printed {
                    this.print_failed(sentence, cx);
                }
            });
        }));
    }

    fn print_failed(&mut self, sentence: String, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.error = Some(translate(&sentence).into_owned());
            model.news = None;
            cx.notify();
        });
    }
}

/// Longer names fail on some disks.
const LONGEST_NAME: usize = 60;

/// The subject makes the name, and it stays inside the chosen folder.
fn pdf_name(subject: &str) -> String {
    let short: String = subject.chars().take(LONGEST_NAME).collect();
    let short = short.replace(['/', '\\', ':'], " ");
    match short.trim().trim_start_matches('.') {
        "" => "Message.pdf".into(),
        short => safe_file_name(&format!("{short}.pdf")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_subject_cannot_name_a_path() {
        assert_eq!(pdf_name("../../.bashrc"), " .. .bashrc.pdf".trim_start());
        assert_eq!(pdf_name("  "), "Message.pdf");
    }

    #[test]
    fn a_name_on_paper_comes_with_its_address() {
        let one = Address {
            name: Some("Your bank".into()),
            email: "a@example.com".into(),
        };
        assert_eq!(people(&[one]), "Your bank <a@example.com>");
        assert_eq!(people(&[]), "");
    }
}
