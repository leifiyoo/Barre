//! Plays a piece: once, or on and on.

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::{Piece, RATE, SoundError};

/// Dropping it ends the sound, with a short fade so that nothing clicks.
pub struct Playing {
    stop: mpsc::Sender<()>,
}

impl Playing {
    /// Lets the piece play to its end by itself.
    pub fn play_out(self) {
        // Fails only if it is over already.
        let _ = self.stop.send(());
    }
}

/// `piece` makes the sound. Returns at once. The making takes a moment, and that much
/// of the beginning is left out, so that the sound stays with a picture that starts
/// now.
pub fn play(piece: fn() -> Piece) -> Playing {
    let (stop, stopped) = mpsc::channel::<()>();
    let started = Instant::now();
    thread::spawn(move || {
        let piece = piece();
        let whole = Duration::from_secs_f64(piece.samples.len() as f64 / 2.0 / f64::from(RATE));
        let ends = piece.again.is_none();
        // Without a speaker there is nothing to hear and nothing to say.
        let Ok((stream, fade)) = open(piece, started) else {
            return;
        };
        let left = || whole.saturating_sub(started.elapsed());
        let stop = match ends {
            true => stopped.recv_timeout(left()),
            // Until its owner drops it.
            false => stopped.recv().map_err(Into::into),
        };
        match stop {
            Ok(()) => thread::sleep(left()),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = fade.send(());
                thread::sleep(FADE + Duration::from_millis(50));
            }
        }
        drop(stream);
    });
    Playing { stop }
}

const FADE: Duration = Duration::from_millis(600);

fn open(piece: Piece, started: Instant) -> Result<(cpal::Stream, mpsc::Sender<()>), SoundError> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or(SoundError::NoSpeaker)?;
    let config = device
        .default_output_config()
        .map_err(|_| SoundError::NoSpeaker)?;
    let (fade, fading) = mpsc::channel();
    let voice = Voice {
        piece,
        step: f64::from(RATE) / f64::from(config.sample_rate().max(1)),
        at: started.elapsed().as_secs_f64() * f64::from(RATE),
        gain: 1.0,
        fall: 0.0,
        fall_step: 1.0 / (FADE.as_secs_f32() * config.sample_rate() as f32),
        fading,
    };
    let stream = match config.sample_format() {
        SampleFormat::F32 => speak::<f32>(&device, config, voice),
        SampleFormat::I16 => speak::<i16>(&device, config, voice),
        SampleFormat::I32 => speak::<i32>(&device, config, voice),
        SampleFormat::U16 => speak::<u16>(&device, config, voice),
        _ => Err(SoundError::NoSpeaker),
    }?;
    stream.play().map_err(|_| SoundError::NoSpeaker)?;
    Ok((stream, fade))
}

fn speak<T>(
    device: &cpal::Device,
    config: cpal::SupportedStreamConfig,
    mut voice: Voice,
) -> Result<cpal::Stream, SoundError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = usize::from(config.channels()).max(1);
    device
        .build_output_stream(
            config.into(),
            move |data: &mut [T], _: &_| {
                for frame in data.chunks_mut(channels) {
                    let [left, right] = voice.next();
                    for (place, sample) in frame.iter_mut().enumerate() {
                        let value = match (channels, place) {
                            (1, _) => (left + right) / 2.0,
                            (_, 0) => left,
                            (_, 1) => right,
                            _ => 0.0,
                        };
                        *sample = T::from_sample(value);
                    }
                }
            },
            |_| {},
            None,
        )
        .map_err(|_| SoundError::NoSpeaker)
}

struct Voice {
    piece: Piece,
    /// Samples of the piece for one of the speaker.
    step: f64,
    at: f64,
    gain: f32,
    /// How much the gain falls with each sample, once it fades.
    fall: f32,
    fall_step: f32,
    fading: mpsc::Receiver<()>,
}

impl Voice {
    fn next(&mut self) -> [f32; 2] {
        if self.fading.try_recv().is_ok() {
            self.fall = self.fall_step;
        }
        let length = self.piece.samples.len() / 2;
        if let Some(again) = self.piece.again.filter(|_| self.at >= length as f64) {
            self.at -= (length - again) as f64;
        }
        let place = self.at as usize;
        let after = match self.piece.again {
            Some(again) if place + 1 >= length => again,
            _ => place + 1,
        };
        let part = self.at.fract() as f32;
        let samples = &self.piece.samples;
        let sample = |side: usize| {
            let now = samples.get(place * 2 + side).copied().unwrap_or(0.0);
            let next = samples.get(after * 2 + side).copied().unwrap_or(0.0);
            (now + (next - now) * part) * self.gain
        };
        let out = [sample(0), sample(1)];
        self.at += self.step;
        self.gain = (self.gain - self.fall).max(0.0);
        out
    }
}
