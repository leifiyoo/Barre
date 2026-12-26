//! Turns the numbers that Whisper answers with back into text.

use std::collections::HashMap;

use crate::SoundError;

pub struct Words {
    /// The bytes of each word, by its number.
    words: HashMap<u32, Vec<u8>>,
    /// Marks such as `<|de|>`, by name.
    marks: HashMap<String, u32>,
}

impl Words {
    /// Reads `tokenizer.json` of the model.
    pub fn read(file: &[u8]) -> Result<Self, SoundError> {
        let all: serde_json::Value =
            serde_json::from_slice(file).map_err(|_| SoundError::BadModel)?;
        let vocabulary = all["model"]["vocab"]
            .as_object()
            .ok_or(SoundError::BadModel)?;
        let bytes = byte_of_letter();
        let words = vocabulary
            .iter()
            .filter_map(|(word, number)| {
                let number = u32::try_from(number.as_u64()?).ok()?;
                let word = word
                    .chars()
                    .filter_map(|letter| bytes.get(&letter).copied());
                Some((number, word.collect()))
            })
            .collect();
        let added = all["added_tokens"].as_array().ok_or(SoundError::BadModel)?;
        let marks = added
            .iter()
            .filter_map(|mark| {
                let name = mark["content"].as_str()?;
                let number = u32::try_from(mark["id"].as_u64()?).ok()?;
                Some((name.to_owned(), number))
            })
            .collect();
        Ok(Self { words, marks })
    }

    pub fn mark(&self, name: &str) -> Result<u32, SoundError> {
        self.marks.get(name).copied().ok_or(SoundError::BadModel)
    }

    /// Marks are left out.
    pub fn text(&self, numbers: &[u32]) -> String {
        let marked = |number: &u32| self.marks.values().any(|mark| mark == number);
        let bytes: Vec<u8> = numbers
            .iter()
            .filter(|number| !marked(number))
            .filter_map(|number| self.words.get(number))
            .flatten()
            .copied()
            .collect();
        String::from_utf8_lossy(&bytes).trim().to_owned()
    }
}

/// The file writes each byte as a letter that can be seen. Printable bytes are
/// themselves, the others follow from U+0100 on.
fn byte_of_letter() -> HashMap<char, u8> {
    let mut other = 0;
    (0..=255_u8)
        .filter_map(|byte| {
            let letter = match byte {
                33..=126 | 161..=172 | 174..=255 => u32::from(byte),
                _ => {
                    other += 1;
                    255 + other
                }
            };
            Some((char::from_u32(letter)?, byte))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_become_bytes_again() {
        let file = br#"{
            "model": {"vocab": {"Gr": 0, "\u00c3\u00bc": 1, "\u00c3\u0141e": 2, "\u0120du": 3}},
            "added_tokens": [{"id": 9, "content": "<|de|>"}]
        }"#;
        let words = Words::read(file).unwrap();
        assert_eq!(words.text(&[9, 0, 1, 2, 3]), "Gr\u{fc}\u{df}e du");
        assert_eq!(words.mark("<|de|>").unwrap(), 9);
        assert!(words.mark("<|xx|>").is_err());
        assert!(Words::read(b"{}").is_err());
        assert!(Words::read(b"no").is_err());
    }
}
