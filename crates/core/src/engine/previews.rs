//! Shows pictures and documents that are attached, so that nobody has to save a
//! file to see what is in it.

use std::sync::Arc;

use barre_mime::{Message, Preview, Sheet, preview};
use barre_worker::Look;
use tokio::sync::Semaphore;

use super::connect::Connect;
use super::open::Opening;
use super::room::Room;
use super::run::Core;
use crate::log;
use crate::protocol::{Event, MOST_PAGES, MessageId, PageSize};
use crate::sandbox::WorkerError;
use crate::sync::{SyncError, Vault};

/// The files of one mail that are shown. The rest can still be opened.
const MOST_FILES: usize = 20;
/// Documents whose pages are drawn at the same time.
const MOST_DOCUMENTS: usize = 4;
const NO_ROOM: &str = "This message has too many files to show them all here.";

/// The attachments that can be shown. Those in `shown` are part of the text.
pub(super) fn previews_in(message: &Message, shown: &[u32]) -> Vec<(u32, Preview)> {
    let files = message.attachments.iter();
    let files = files.filter(|file| !shown.contains(&file.part));
    let files = files.filter_map(|file| Some((file.part, preview(file)?)));
    files.take(MOST_FILES).collect()
}

/// Draws the pages of one file.
struct Drawer {
    views: Arc<Vault>,
    readers: Arc<Semaphore>,
    room: Arc<Room>,
    look: Look,
}

impl Drawer {
    /// `None` if the file is not there any more.
    async fn file(&self, id: MessageId, part: u32) -> Result<Option<Arc<Vec<u8>>>, SyncError> {
        let turn = self.readers.clone().acquire_owned().await;
        let turn = turn.map_err(|_| SyncError::Stopped)?;
        let file = self.views.run(move |views| {
            let _turn = turn;
            let raw = views.raw(id)?;
            Ok(raw.and_then(|raw| views.reader.attachment(raw, part).ok()))
        });
        Ok(file.await?.map(Arc::new))
    }

    /// The error is a sentence.
    async fn page(
        &self,
        file: Arc<Vec<u8>>,
        number: u32,
    ) -> Result<Result<Sheet, String>, SyncError> {
        let turn = self.readers.clone().acquire_owned().await;
        let turn = turn.map_err(|_| SyncError::Stopped)?;
        let look = self.look;
        let drawn = self.views.run(move |views| {
            let _turn = turn;
            Ok(views.reader.document(file.to_vec(), number, look))
        });
        Ok(match drawn.await? {
            Ok(sheet) if self.room.take(&sheet.bitmap) => Ok(sheet),
            Ok(_) => Err(NO_ROOM.into()),
            Err(WorkerError::Page(error)) => Err(error.to_string()),
            Err(error) => {
                log::note(&format!("a document was not drawn: {error}"));
                Err("This document cannot be shown here.".into())
            }
        })
    }
}

fn look(PageSize { width, scale }: PageSize) -> Look {
    Look {
        width,
        scale,
        strip_tracking: false,
    }
}

impl<C: Connect> Opening<C> {
    /// The pictures, and the first page of each document.
    pub(super) async fn show_previews(&self, files: Vec<(u32, Preview)>) -> Result<(), SyncError> {
        for (part, kind) in files {
            if kind == Preview::Picture {
                self.show_pictures(vec![part], None).await?;
                continue;
            }
            let drawer = Drawer {
                views: self.views.clone(),
                readers: self.readers.clone(),
                room: self.room.clone(),
                look: look(*self.page_size.borrow()),
            };
            if let Some(file) = drawer.file(self.id, part).await? {
                let sheet = drawer.page(file, 0).await?.map(Arc::new);
                self.emit(Event::Sheet {
                    id: self.id,
                    part,
                    number: 0,
                    sheet,
                });
            }
        }
        Ok(())
    }
}

impl<C: Connect> Core<C> {
    /// All pages after the first, which is there already.
    pub fn show_pages(&mut self, id: MessageId, part: u32) {
        while self.paging.try_join_next().is_some() {}
        if self.open != Some(id) || self.paging.len() >= MOST_DOCUMENTS {
            return;
        }
        let drawer = Drawer {
            views: self.views.clone(),
            readers: self.readers.clone(),
            room: self.room.clone(),
            look: look(*self.page_size.borrow()),
        };
        let events = self.events.clone();
        self.paging.spawn(async move {
            let pages = async {
                let Some(file) = drawer.file(id, part).await? else {
                    return Ok(());
                };
                for number in 1..MOST_PAGES {
                    let sheet = drawer.page(file.clone(), number).await?.map(Arc::new);
                    let last = !matches!(&sheet, Ok(sheet) if number + 1 < sheet.pages);
                    // Fails only when the window is gone.
                    let _ = events.try_send(Event::Sheet {
                        id,
                        part,
                        number,
                        sheet,
                    });
                    if last {
                        break;
                    }
                }
                Ok::<_, SyncError>(())
            };
            if let Err(error) = pages.await {
                log::note(&log::describe(&error));
            }
        });
    }
}
