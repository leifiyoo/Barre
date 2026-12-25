//! Prints the open message, or saves it as a PDF with the printer of Windows that
//! does that.

use barre_core::mime::{Address, Bitmap, sheets};
use barre_core::protocol::{Command, Opened, Printing};
use barre_platform::print::{Part, Picture, print};
use gpui::{Context, Window};
use jiff::tz::TimeZone;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use super::ReaderPane;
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
        names.push(format!("{} more", all.len() - MOST_NAMES));
    }
    names.join(", ")
}

fn head(opened: &Opened) -> Vec<(String, String)> {
    let headers = &opened.message.headers;
    let date = headers
        .date
        .map(|date| long_date(date, &TimeZone::system()));
    let subject = match headers.subject.trim() {
        "" => "(No subject)".into(),
        subject => one_line(subject),
    };
    let lines = [
        ("", subject),
        ("From", people(&headers.from)),
        ("To", people(&headers.to)),
        ("Cc", people(&headers.cc)),
        ("Date", date.unwrap_or_default()),
    ];
    let lines = lines.into_iter().filter(|(_, value)| !value.is_empty());
    lines.map(|(label, value)| (label.into(), value)).collect()
}

/// Blocks until the dialog is closed. The error is a sentence.
fn put_on_paper(window: isize, name: &str, pictures: &[Bitmap]) -> Result<(), String> {
    let all: Vec<_> = pictures
        .iter()
        .map(|one| Picture {
            width: one.width,
            rgba: &one.rgba,
        })
        .collect();
    let lay_out = |width, height| {
        let sheets = sheets(pictures, width, height).into_iter();
        let part = |slice: barre_core::mime::Slice| Part {
            picture: slice.picture,
            from: slice.from,
            rows: slice.rows,
            top: slice.top,
            height: slice.height,
        };
        sheets
            .map(|sheet| sheet.into_iter().map(part).collect())
            .collect()
    };
    let done = print(window, name, &all, lay_out);
    done.map(|_| ()).map_err(|error| error.to_string())
}

impl ReaderPane {
    pub fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // One dialog at a time.
        if self.printing.is_some() {
            return;
        }
        let model = self.model.read(cx);
        let (Some(id), Some(opened)) = (model.open, model.opened.clone()) else {
            return;
        };
        let handle = HasWindowHandle::window_handle(window).map(|handle| handle.as_raw());
        let Ok(RawWindowHandle::Win32(handle)) = handle else {
            return;
        };
        let owner = handle.hwnd.get();
        let head = head(&opened);
        let name = head.first().map(|(_, subject)| subject.clone());
        let (done, answer) = async_channel::bounded(1);
        model.send(Command::Print(Printing {
            id,
            head,
            text: opened.message.text.clone(),
            designed: !matches!(model.design, Design::None) && !model.as_text,
            done,
        }));
        self.printing = Some(cx.spawn(async move |this, cx| {
            // Closed without an answer if another message was opened.
            let drawn = answer.recv().await.ok();
            let printed = match drawn {
                Some(Ok(pictures)) => {
                    let (done, printed) = async_channel::bounded(1);
                    let name = name.unwrap_or_default();
                    // The dialog runs a loop of its own, which needs its own thread.
                    let thread = std::thread::Builder::new().name("print".into());
                    let started = thread.spawn(move || {
                        // Fails only when nobody waits any more.
                        let _ = done.try_send(put_on_paper(owner, &name, &pictures));
                    });
                    match started {
                        Ok(_) => printed.recv().await.unwrap_or(Ok(())),
                        Err(_) => Err("Printing could not start.".into()),
                    }
                }
                Some(Err(sentence)) => Err(sentence),
                None => Ok(()),
            };
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.printing = None;
                if let Err(sentence) = printed {
                    this.model.update(cx, |model, cx| {
                        model.error = Some(sentence);
                        model.news = None;
                        cx.notify();
                    });
                }
            });
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
