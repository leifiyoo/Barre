//! Brings what a microphone delivers to one channel at 16,000 samples a second.

use crate::HEARD_RATE;

/// Each new sample is the mean of the old ones around its place. That is enough
/// for speech, and keeps high tones from turning into noise.
pub fn to_heard(samples: &[f32], rate: u32) -> Vec<f32> {
    if rate == HEARD_RATE || rate == 0 || samples.is_empty() {
        return samples.to_vec();
    }
    let step = f64::from(rate) / f64::from(HEARD_RATE);
    let count = (samples.len() as f64 / step).floor() as usize;
    (0..count)
        .map(|at| {
            let from = (at as f64 * step) as usize;
            let to = (((at + 1) as f64 * step) as usize).clamp(from + 1, samples.len());
            let part = samples.get(from..to).unwrap_or_default();
            match part.len() {
                0 => samples.get(from).copied().unwrap_or_default(),
                length => part.iter().sum::<f32>() / length as f32,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_stays_a_second() {
        for rate in [8_000, 16_000, 44_100, 48_000] {
            let second = vec![0.5; rate as usize];
            let heard = to_heard(&second, rate);
            assert!(heard.len().abs_diff(HEARD_RATE as usize) <= 1, "{rate}");
            assert!(heard.iter().all(|sample| (sample - 0.5).abs() < 1e-6));
        }
        assert!(to_heard(&[], 48_000).is_empty());
    }
}
