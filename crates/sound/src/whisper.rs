//! Writes down what was said, with a Whisper model that lies on this computer.

use std::path::Path;

use candle_core::{Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::{self as model, Config, audio, model::Whisper};

use crate::words::Words;
use crate::{SoundError, mel};

/// The languages that are told apart. Others are written as the closest of these.
const LANGUAGES: [&str; 12] = [
    "en", "de", "fr", "es", "it", "pt", "nl", "pl", "tr", "ru", "uk", "ar",
];
/// Shorter than this is a slip of the finger.
const SHORTEST: usize = 16_000 / 2;

/// The loaded model. It takes a few hundred MB, so it is dropped after use.
pub struct Speech {
    model: Whisper,
    config: Config,
    words: Words,
}

impl Speech {
    /// `folder` holds `config.json`, `tokenizer.json` and `model.safetensors`,
    /// checked by whoever put them there.
    pub fn load(folder: &Path) -> Result<Self, SoundError> {
        let read = |file| std::fs::read(folder.join(file)).map_err(|_| SoundError::BadModel);
        let config: Config =
            serde_json::from_slice(&read("config.json")?).map_err(|_| SoundError::BadModel)?;
        let words = Words::read(&read("tokenizer.json")?)?;
        let weights = read("model.safetensors")?;
        let weights = VarBuilder::from_buffered_safetensors(weights, model::DTYPE, &Device::Cpu)
            .map_err(|_| SoundError::BadModel)?;
        let model = Whisper::load(&weights, config.clone()).map_err(|_| SoundError::BadModel)?;
        Ok(Self {
            model,
            config,
            words,
        })
    }

    /// `samples` is one channel at `HEARD_RATE`. Empty if nothing was said.
    pub fn text(&mut self, samples: &[f32]) -> Result<String, SoundError> {
        if samples.len() < SHORTEST {
            return Ok(String::new());
        }
        self.heard(samples).map_err(|_| SoundError::NotUnderstood)
    }

    fn heard(&mut self, samples: &[f32]) -> candle_core::Result<String> {
        let mut said = Vec::new();
        let mut language = None;
        // The model looks at 30 seconds at a time.
        for part in samples.chunks(model::N_SAMPLES) {
            if part.len() < SHORTEST {
                continue;
            }
            let mut whole = part.to_vec();
            whole.resize(model::N_SAMPLES, 0.0);
            let bands = self.config.num_mel_bins;
            let mel = audio::pcm_to_mel(&self.config, &whole, &mel::filters(bands));
            let frames = mel.len() / bands;
            let mel = Tensor::from_vec(mel, (1, bands, frames), &Device::Cpu)?;
            let mel = mel.narrow(2, 0, frames.min(model::N_FRAMES))?;
            self.model.reset_kv_cache();
            let encoded = self.model.encoder.forward(&mel, true)?;
            let tongue = match language {
                Some(tongue) => tongue,
                None => self.language(&encoded)?,
            };
            language = Some(tongue);
            said.push(self.decode(&encoded, tongue)?);
        }
        said.retain(|text| !text.is_empty());
        Ok(said.join(" "))
    }

    fn mark(&self, name: &str) -> candle_core::Result<u32> {
        self.words
            .mark(name)
            .map_err(|error| candle_core::Error::Msg(error.to_string()))
    }

    /// The number of the mark of the language that is spoken.
    fn language(&mut self, encoded: &Tensor) -> candle_core::Result<u32> {
        let start = self.mark(model::SOT_TOKEN)?;
        let token = Tensor::new(&[[start]], &Device::Cpu)?;
        let decoded = self.model.decoder.forward(&token, encoded, true)?;
        let logits = self.model.decoder.final_linear(&decoded.narrow(1, 0, 1)?)?;
        let logits = logits.flatten_all()?.to_vec1::<f32>()?;
        let score = |mark: &u32| logits.get(*mark as usize).copied().unwrap_or(f32::MIN);
        let marks = LANGUAGES
            .iter()
            .filter_map(|code| self.words.mark(&format!("<|{code}|>")).ok());
        marks
            .max_by(|one, other| score(one).total_cmp(&score(other)))
            .ok_or_else(|| candle_core::Error::Msg("no language".into()))
    }

    /// Always takes the likeliest next word, until the model says it is done.
    fn decode(&mut self, encoded: &Tensor, language: u32) -> candle_core::Result<String> {
        let end = self.mark(model::EOT_TOKEN)?;
        let mut numbers = vec![
            self.mark(model::SOT_TOKEN)?,
            language,
            self.mark(model::TRANSCRIBE_TOKEN)?,
            self.mark(model::NO_TIMESTAMPS_TOKEN)?,
        ];
        let start = numbers.len();
        self.model.reset_kv_cache();
        for step in 0..self.config.max_target_positions / 2 {
            let new = match step {
                0 => numbers.as_slice(),
                _ => numbers.get(numbers.len() - 1..).unwrap_or_default(),
            };
            let tokens = Tensor::new(new, &Device::Cpu)?.unsqueeze(0)?;
            let decoded = self.model.decoder.forward(&tokens, encoded, step == 0)?;
            let last = decoded.dim(1)?.saturating_sub(1);
            let logits = self
                .model
                .decoder
                .final_linear(&decoded.narrow(1, last, 1)?)?;
            let logits = logits.squeeze(0)?.squeeze(0)?;
            let mut scores = logits.to_dtype(candle_core::DType::F32)?.to_vec1::<f32>()?;
            for skipped in &self.config.suppress_tokens {
                if let Some(score) = scores.get_mut(*skipped as usize) {
                    *score = f32::MIN;
                }
            }
            let best = scores
                .iter()
                .enumerate()
                .max_by(|one, other| one.1.total_cmp(other.1))
                .and_then(|(number, _)| u32::try_from(number).ok())
                .unwrap_or(end);
            if best == end || repeats(numbers.get(start..).unwrap_or_default(), best) {
                break;
            }
            numbers.push(best);
        }
        Ok(self.words.text(numbers.get(start..).unwrap_or_default()))
    }
}

/// On silence or noise Whisper can say the same words forever.
fn repeats(said: &[u32], next: u32) -> bool {
    const PERIODS: std::ops::RangeInclusive<usize> = 1..=8;
    const TIMES: usize = 5;
    let all: Vec<u32> = said.iter().copied().chain([next]).collect();
    PERIODS.clone().any(|period| {
        let length = period * TIMES;
        all.len() >= length
            && all.get(all.len() - length..).is_some_and(|tail| {
                tail.chunks(period)
                    .all(|one| Some(one) == tail.get(..period))
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loop_is_noticed_and_speech_is_not() {
        assert!(repeats(&[7, 7, 7, 7], 7));
        assert!(repeats(&[1, 2, 1, 2, 1, 2, 1, 2, 1], 2));
        assert!(!repeats(&[1, 2, 3, 4, 1, 2, 3], 4));
    }

    #[test]
    fn a_folder_without_a_model_is_refused() {
        assert!(Speech::load(Path::new("does-not-exist")).is_err());
    }
}
