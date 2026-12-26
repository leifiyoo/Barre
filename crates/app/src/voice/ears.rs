//! The microphone and the speech model, or invented ones for the demo and tests.

use std::path::PathBuf;

use barre_core::speech;
use barre_core::update::Web;
use barre_sound::{Recorder, Speech};

/// One recording that is running.
pub trait Ear: Send {
    /// How loud it is now, from 0 to 1.
    fn level(&self) -> f32;
    /// Closes the microphone and gives what it heard.
    fn stop(self: Box<Self>) -> Vec<f32>;
}

/// Everything here blocks. Errors are sentences for the user.
pub trait Ears: Send + Sync {
    /// Whether the speech model is on this computer.
    fn ready(&self) -> bool;
    /// What getting it takes, in MB.
    fn megabytes(&self) -> u64;
    fn get_ready(&self, progress: &mut dyn FnMut(u8)) -> Result<(), String>;
    fn listen(&self) -> Result<Box<dyn Ear>, String>;
    /// Empty if nothing was said.
    fn words(&self, samples: &[f32]) -> Result<String, String>;
}

pub struct RealEars {
    /// Where the speech model lies.
    pub folder: PathBuf,
}

impl Ears for RealEars {
    fn ready(&self) -> bool {
        speech::is_there(&self.folder)
    }

    fn megabytes(&self) -> u64 {
        speech::megabytes()
    }

    fn get_ready(&self, progress: &mut dyn FnMut(u8)) -> Result<(), String> {
        speech::download(&Web::new(), &self.folder, progress).map_err(|error| error.to_string())
    }

    fn listen(&self) -> Result<Box<dyn Ear>, String> {
        let recorder = Recorder::start().map_err(|error| error.to_string())?;
        Ok(Box::new(recorder))
    }

    fn words(&self, samples: &[f32]) -> Result<String, String> {
        // Loaded for this once: it is large, and mails are not spoken all day.
        let mut model = Speech::load(&self.folder).map_err(|error| error.to_string())?;
        model.text(samples).map_err(|error| error.to_string())
    }
}

impl Ear for Recorder {
    fn level(&self) -> f32 {
        Recorder::level(self)
    }

    fn stop(self: Box<Self>) -> Vec<f32> {
        (*self).stop()
    }
}

/// What the demo hears, whatever is said.
pub const INVENTED: &str = "Send a mail to Mia that I can not make it on Thursday.";

pub struct InventedEars;

struct InventedEar(std::time::Instant);

impl Ear for InventedEar {
    fn level(&self) -> f32 {
        let time = self.0.elapsed().as_secs_f32();
        (0.55 + 0.3 * (time * 7.0).sin() * (time * 2.3).sin()).clamp(0.0, 1.0)
    }

    fn stop(self: Box<Self>) -> Vec<f32> {
        Vec::new()
    }
}

impl Ears for InventedEars {
    fn ready(&self) -> bool {
        true
    }

    fn megabytes(&self) -> u64 {
        0
    }

    fn get_ready(&self, progress: &mut dyn FnMut(u8)) -> Result<(), String> {
        progress(100);
        Ok(())
    }

    fn listen(&self) -> Result<Box<dyn Ear>, String> {
        Ok(Box::new(InventedEar(std::time::Instant::now())))
    }

    fn words(&self, _: &[f32]) -> Result<String, String> {
        Ok(INVENTED.to_owned())
    }
}
