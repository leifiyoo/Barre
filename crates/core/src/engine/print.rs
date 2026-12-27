//! Draws the open message for the printer. The header is a picture of its own, so
//! that nothing in the mail can change it.

use std::sync::{Arc, PoisonError};

use barre_mime::Bitmap;
use barre_worker::Look;

use super::connect::Connect;
use super::run::Core;
use crate::log;
use crate::protocol::{Paper, Printed, Printing, Saving};
use crate::sandbox::{Files, WorkerError};
use crate::sync::SyncError;

/// In the units of a mail, which is drawn for about 600.
const WIDTH: f32 = 720.0;
/// Sharp enough on paper. The worker draws long mails less sharp by itself.
const SCALE: f32 = 2.5;
const FAILED: &str = "This message cannot be printed.";

impl<C: Connect> Core<C> {
    pub fn print(&mut self, order: Printing) {
        if self.open != Some(order.id) {
            return;
        }
        let canvas = self.canvas.lock().unwrap_or_else(PoisonError::into_inner);
        // What the reader shows, with the pictures that are there.
        let designed = canvas.as_ref().filter(|_| order.designed).cloned();
        drop(canvas);
        let strip_tracking = self.settings.strip_tracking;
        let readers = self.readers.clone();
        let views = self.views.clone();
        self.paging.spawn(async move {
            let Printing {
                head, text, done, ..
            } = order;
            let head = head_page(&head);
            let (body, files) = match designed {
                Some(canvas) => (canvas.html.clone(), canvas.files()),
                None => (text_page(&text), Files::new()),
            };
            let Ok(turn) = readers.acquire_owned().await else {
                return;
            };
            let parts = vec![(head, Files::new()), (body, files)];
            let drawn = views.run(move |views| {
                let _turn = turn;
                let look = Look {
                    width: WIDTH,
                    scale: SCALE,
                    strip_tracking,
                };
                let pictures = parts.iter().map(|(html, files)| {
                    Ok(views.reader.draw(html.clone(), files.clone(), look)?.bitmap)
                });
                let pictures: Result<Vec<Bitmap>, WorkerError> = pictures.collect();
                Ok(pictures.map(|pictures| Printed {
                    pictures,
                    paper: Arc::new(Paper { parts, look }),
                }))
            });
            // Fails only when nobody waits any more.
            let _ = done.try_send(answer(drawn.await));
        });
    }

    /// Writes the PDF of what was drawn for paper.
    pub fn save_pdf(&mut self, order: Saving) {
        let readers = self.readers.clone();
        let views = self.views.clone();
        self.paging.spawn(async move {
            let Saving {
                paper,
                width,
                sheets,
                done,
            } = order;
            let Ok(turn) = readers.acquire_owned().await else {
                return;
            };
            let made = views.run(move |views| {
                let _turn = turn;
                let Paper { parts, look } = &*paper;
                Ok(views.reader.pdf(parts.clone(), *look, width, sheets))
            });
            // Fails only when nobody waits any more.
            let _ = done.try_send(answer(made.await));
        });
    }
}

/// What the worker said, or a sentence about why it said nothing.
fn answer<T>(said: Result<Result<T, WorkerError>, SyncError>) -> Result<T, String> {
    match said {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(WorkerError::Page(error))) => Err(error.to_string()),
        Ok(Err(error)) => {
            log::note(&format!("a message was not drawn for printing: {error}"));
            Err(FAILED.into())
        }
        Err(error) => {
            log::note(&log::describe(&error));
            Err(FAILED.into())
        }
    }
}

/// Lines such as "From" and who, below the subject.
fn head_page(head: &[(String, String)]) -> String {
    let mut page = String::from(
        "<body style='margin:0;padding:0 8px;font:13px/20px sans-serif;color:#171717;\
         overflow-wrap:anywhere'>",
    );
    for (label, value) in head {
        if label.is_empty() {
            page.push_str("<div style='font-size:18px;line-height:24px;margin-bottom:8px'><b>");
            escape(value, &mut page);
            page.push_str("</b></div>");
        } else {
            page.push_str("<div>");
            escape(label, &mut page);
            page.push_str(": ");
            escape(value, &mut page);
            page.push_str("</div>");
        }
    }
    page.push_str("<div style='border-top:1px solid #a3a3a3;margin:12px 0 8px'></div></body>");
    page
}

fn text_page(text: &str) -> String {
    let mut page = String::from(
        "<body style='margin:0;padding:0 8px;color:#171717'><div style='white-space:pre-wrap;\
         overflow-wrap:anywhere;font:14px/21px sans-serif'>",
    );
    escape(text, &mut page);
    // A mail without text still has its header to print.
    page.push_str("\u{a0}</div></body>");
    page
}

fn escape(text: &str, html: &mut String) {
    for sign in text.chars() {
        match sign {
            '&' => html.push_str("&amp;"),
            '<' => html.push_str("&lt;"),
            '>' => html.push_str("&gt;"),
            sign => html.push(sign),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_cannot_bring_its_own_html() {
        let head = head_page(&[
            (String::new(), "<img src=x>".into()),
            ("From".into(), "Mia <mia@example.com>".into()),
        ]);
        assert!(head.contains("<b>&lt;img src=x&gt;</b>"));
        assert!(head.contains("From: Mia &lt;mia@example.com&gt;"));
        assert!(text_page("a </div><b> & c").contains("a &lt;/div&gt;&lt;b&gt; &amp; c"));
    }
}
