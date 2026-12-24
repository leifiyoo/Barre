use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use async_channel::{Receiver, Sender, unbounded};
use barre_core::protocol::{Command, Engine, Event, Service};

use super::DemoState;
use super::painter::Painter;
use super::world::World;

/// Answers every command at once from memory. Nothing survives a restart.
pub struct DemoEngine {
    world: Mutex<World>,
    events: Receiver<Event>,
}

impl DemoEngine {
    /// `now` in seconds since 1970. The invented mail is dated back from it.
    /// `worker` draws the designed mails.
    pub fn new(state: DemoState, now: i64, worker: Option<PathBuf>) -> Self {
        // Unbounded, because the reader is the window and it may be busy. The
        // world only speaks when it is spoken to, so the queue stays short.
        let (sender, events): (Sender<Event>, _) = unbounded();
        let painter = worker.and_then(|worker| Painter::start(worker, sender.clone()));
        let mut world = World::new(state, now, sender, painter);
        world.greet();
        Self {
            world: Mutex::new(world),
            events,
        }
    }
}

impl Engine for DemoEngine {
    fn send(&self, command: Command) {
        self.world
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .handle(command);
    }

    fn offers(&self, _: Service) -> bool {
        true
    }

    fn events(&self) -> Receiver<Event> {
        self.events.clone()
    }
}
