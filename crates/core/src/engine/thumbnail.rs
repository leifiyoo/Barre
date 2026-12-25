//! The small views of pictures that are being attached. They may come from
//! strangers, so they are read in the sandbox like all pictures.

use std::sync::Arc;

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Event, Ticket};

impl<C: Connect> Core<C> {
    pub(super) fn show_thumbnail(&mut self, ticket: Ticket, file: Vec<u8>) {
        while self.thumbnails.try_join_next().is_some() {}
        let (views, events) = (self.views.clone(), self.events.clone());
        let readers = self.readers.clone();
        self.thumbnails.spawn(async move {
            // Fails only when the engine ends.
            let Ok(_turn) = readers.acquire_owned().await else {
                return;
            };
            let picture = views.run(move |views| Ok(views.reader.image(file).ok()));
            let picture = picture.await.ok().flatten().map(Arc::new);
            // Fails only when the window is gone.
            let _ = events.try_send(Event::Thumbnail(ticket, picture));
        });
    }
}
