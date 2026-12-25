//! Shows designed mails the way their sender made them. A page is drawn at once
//! with what the mail holds, and again when pictures or another size arrive.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use barre_mime::Preview;
use barre_worker::Look;
use tokio::sync::{Notify, watch};
use tokio::time::sleep;

use super::connect::Connect;
use super::open::{MOST_PICTURES, Opening};
use super::run::Core;
use crate::log;
use crate::protocol::{Event, PageSize};
use crate::sandbox::Files;
use crate::sync::SyncError;

/// Pictures often come in groups, and a window that is resized changes with every
/// frame.
const PAUSE: Duration = Duration::from_millis(120);
/// More does not fit through the pipe to the worker.
const LARGEST_SUM: usize = 40 * 1024 * 1024;

impl<C: Connect> Core<C> {
    pub fn set_page_size(&self, size: PageSize) {
        self.page_size.send_if_modified(|now| {
            let new = *now != size;
            *now = size;
            new
        });
    }
}

/// What is left to do once the text of a message is shown.
pub(super) struct Rest {
    pub page: Option<String>,
    /// The parts of the mail with its pictures.
    pub own: Vec<u32>,
    /// Attachments that can be shown.
    pub files: Vec<(u32, Preview)>,
    /// Pictures on servers.
    pub far: Vec<String>,
}

/// A page and the pictures that arrived for it.
pub(super) struct Canvas {
    pub html: String,
    files: Mutex<Files>,
    changed: Notify,
}

impl Canvas {
    fn new(html: String) -> Arc<Self> {
        Arc::new(Self {
            html,
            files: Mutex::default(),
            changed: Notify::new(),
        })
    }

    pub fn add(&self, url: String, file: Vec<u8>) {
        let mut files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        let sum: usize = files.values().map(Vec::len).sum();
        if sum + file.len() <= LARGEST_SUM {
            files.insert(url, file);
            self.changed.notify_one();
        }
    }

    pub fn files(&self) -> Files {
        let files = self.files.lock().unwrap_or_else(PoisonError::into_inner);
        files.clone()
    }
}

impl<C: Connect> Opening<C> {
    /// For a page it goes on until another message is opened.
    pub(super) async fn show_rest(self: &Arc<Self>, rest: Rest) -> Result<(), SyncError> {
        let Rest {
            page,
            own,
            files,
            mut far,
        } = rest;
        let Some(canvas) = page.map(Canvas::new) else {
            self.show_pictures(own, None).await?;
            self.show_previews(files).await?;
            self.show_far_pictures(far, None).await;
            return Ok(());
        };
        *self.canvas.lock().unwrap_or_else(PoisonError::into_inner) = Some(canvas.clone());
        let mut size = self.page_size.clone();
        let missing = self.draw(&canvas, &mut size).await?;
        if missing.is_none() {
            self.emit(Event::Page(self.id, None));
        }
        // The text does not know the pictures behind it.
        for url in missing.unwrap_or_default() {
            if far.len() < MOST_PICTURES && !far.contains(&url) {
                far.push(url);
            }
        }
        let pictures = async {
            self.show_pictures(own, Some(&canvas)).await?;
            self.show_previews(files).await?;
            self.show_far_pictures(far, Some(&canvas)).await;
            Ok(())
        };
        let drawing = async {
            loop {
                tokio::select! {
                    () = canvas.changed.notified() => {}
                    changed = size.changed() => if changed.is_err() {
                        return Ok(());
                    },
                }
                sleep(PAUSE).await;
                self.draw(&canvas, &mut size).await?;
            }
        };
        tokio::try_join!(pictures, drawing).map(|_| ())
    }

    /// The pictures that are missing, or `None` if the page cannot be drawn. What was
    /// shown before stays then.
    async fn draw(
        &self,
        canvas: &Arc<Canvas>,
        size: &mut watch::Receiver<PageSize>,
    ) -> Result<Option<Vec<String>>, SyncError> {
        let PageSize { width, scale } = *size.borrow_and_update();
        let look = Look {
            width,
            scale,
            strip_tracking: self.settings.strip_tracking,
        };
        let turn = self.turn().await?;
        let canvas = canvas.clone();
        let drawn = self.views.run(move |views| {
            let _turn = turn;
            let html = canvas.html.clone();
            Ok(views.reader.draw(html, canvas.files(), look))
        });
        Ok(match drawn.await? {
            Ok(page) => {
                let missing = page.missing.clone();
                self.emit(Event::Page(self.id, Some(Arc::new(page))));
                Some(missing)
            }
            Err(error) => {
                log::note(&format!("a page was not drawn: {error}"));
                None
            }
        })
    }
}
