//! The microphone. It is open only while a `Recorder` lives.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, SizedSample};

use crate::SoundError;
use crate::resample::to_heard;

/// Longer than a mail that is spoken. What comes after it is left out.
pub const LONGEST: Duration = Duration::from_secs(90);

#[derive(Default)]
struct Heard {
    /// One channel, at the rate of the microphone.
    samples: Mutex<Vec<f32>>,
    /// The loudness of the last moment, as the bits of a number from 0 to 1.
    level: AtomicU32,
}

/// Listens from `start` until it is stopped or dropped. The stream lives on its
/// own thread, because it may not move between threads.
pub struct Recorder {
    heard: Arc<Heard>,
    rate: u32,
    stop: mpsc::Sender<()>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Recorder {
    /// Blocks until the microphone is open.
    pub fn start() -> Result<Self, SoundError> {
        let heard = Arc::new(Heard::default());
        let (stop, stopped) = mpsc::channel::<()>();
        let (ready, opened) = mpsc::channel();
        let shared = heard.clone();
        let thread = thread::spawn(move || {
            let stream = match open(shared) {
                Ok((stream, rate)) => {
                    let _ = ready.send(Ok(rate));
                    stream
                }
                Err(error) => {
                    let _ = ready.send(Err(error));
                    return;
                }
            };
            // Ends with `stop`, or when the recorder is gone.
            while let Err(RecvTimeoutError::Timeout) =
                stopped.recv_timeout(Duration::from_secs(1))
            {}
            drop(stream);
        });
        let rate = opened.recv().map_err(|_| SoundError::NoMicrophone)??;
        Ok(Self {
            heard,
            rate,
            stop,
            thread: Some(thread),
        })
    }

    /// How loud it is now, from 0 to 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.heard.level.load(Ordering::Relaxed))
    }

    /// Closes the microphone and gives what it heard, at `HEARD_RATE`.
    pub fn stop(mut self) -> Vec<f32> {
        self.close();
        let samples = match self.heard.samples.lock() {
            Ok(samples) => samples,
            Err(broken) => broken.into_inner(),
        };
        to_heard(&samples, self.rate)
    }

    fn close(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.close();
    }
}

fn open(heard: Arc<Heard>) -> Result<(cpal::Stream, u32), SoundError> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or(SoundError::NoMicrophone)?;
    let config = device.default_input_config().map_err(refused)?;
    let stream = match config.sample_format() {
        SampleFormat::F32 => listen::<f32>(&device, config, heard),
        SampleFormat::I16 => listen::<i16>(&device, config, heard),
        SampleFormat::I32 => listen::<i32>(&device, config, heard),
        SampleFormat::U16 => listen::<u16>(&device, config, heard),
        _ => Err(SoundError::NoMicrophone),
    }?;
    stream.play().map_err(refused)?;
    Ok((stream, config.sample_rate()))
}

fn listen<T>(
    device: &cpal::Device,
    config: cpal::SupportedStreamConfig,
    heard: Arc<Heard>,
) -> Result<cpal::Stream, SoundError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels()).max(1);
    let most = config.sample_rate() as usize * LONGEST.as_secs() as usize;
    device
        .build_input_stream(
            config.into(),
            move |data: &[T], _: &_| keep(&heard, data, channels, most),
            |_| {},
            None,
        )
        .map_err(refused)
}

fn keep<T>(heard: &Heard, data: &[T], channels: usize, most: usize)
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let mono = data.chunks(channels).map(|frame| {
        let sum: f32 = frame.iter().map(|sample| f32::from_sample(*sample)).sum();
        sum / channels as f32
    });
    let mono: Vec<f32> = mono.collect();
    heard
        .level
        .store(loudness(&mono).to_bits(), Ordering::Relaxed);
    if let Ok(mut samples) = heard.samples.lock() {
        let room = most.saturating_sub(samples.len());
        samples.extend(mono.iter().take(room));
    }
}

/// From the mean of the squares. Speech is far below full scale, so it is
/// stretched.
fn loudness(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let squares: f32 = samples.iter().map(|sample| sample * sample).sum();
    ((squares / samples.len() as f32).sqrt() * 6.0).clamp(0.0, 1.0)
}

/// Windows answers a microphone that privacy settings block with an error of the
/// device.
fn refused(_: cpal::Error) -> SoundError {
    SoundError::Refused
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ears_become_one_and_silence_is_quiet() {
        let heard = Heard::default();
        keep(&heard, &[1.0_f32, 0.0, 0.0, 0.0], 2, 10);
        assert_eq!(*heard.samples.lock().unwrap(), [0.5, 0.0]);
        keep(&heard, &[0.0_f32; 100], 1, 10);
        assert_eq!(heard.samples.lock().unwrap().len(), 10);
        assert_eq!(heard.level.load(Ordering::Relaxed), 0);
        assert_eq!(loudness(&[1.0; 8]), 1.0);
    }
}
