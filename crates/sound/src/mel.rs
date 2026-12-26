//! The bands that Whisper looks at, computed as its makers do, so that no file
//! has to come along.

const BINS: usize = 201;
/// Half of `HEARD_RATE`, the highest tone there is.
const HIGHEST: f64 = 8_000.0;

/// Frequency to place on a scale that hears like we do: even up to 1 kHz, then
/// logarithmic.
fn to_mel(frequency: f64) -> f64 {
    match frequency < 1_000.0 {
        true => frequency * 3.0 / 200.0,
        false => 15.0 + (frequency / 1_000.0).ln() / (6.4_f64.ln() / 27.0),
    }
}

fn from_mel(mel: f64) -> f64 {
    match mel < 15.0 {
        true => mel * 200.0 / 3.0,
        false => 1_000.0 * ((mel - 15.0) * (6.4_f64.ln() / 27.0)).exp(),
    }
}

/// `bands` rows of 201 weights, one triangle each.
pub fn filters(bands: usize) -> Vec<f32> {
    let top = to_mel(HIGHEST);
    let edges: Vec<f64> = (0..bands + 2)
        .map(|at| from_mel(top * at as f64 / (bands + 1) as f64))
        .collect();
    let mut all = Vec::with_capacity(bands * BINS);
    for triangle in edges.windows(3) {
        let &[low, middle, high] = triangle else {
            continue;
        };
        all.extend((0..BINS).map(|bin| {
            let frequency = bin as f64 * HIGHEST / (BINS - 1) as f64;
            let rising = (frequency - low) / (middle - low);
            let falling = (high - frequency) / (high - middle);
            let weight = rising.min(falling).max(0.0) * 2.0 / (high - low);
            weight as f32
        }));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_band_hears_something_and_they_climb() {
        let all = filters(80);
        assert_eq!(all.len(), 80 * BINS);
        let peaks: Vec<usize> = all
            .chunks(BINS)
            .map(|band| {
                assert!(band.iter().any(|weight| *weight > 0.0));
                let strongest = band.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1));
                strongest.map(|(bin, _)| bin).unwrap_or_default()
            })
            .collect();
        assert!(peaks.is_sorted());
        // The first weight of the first band in the file of the makers.
        assert!((all[1] - 0.024_862_6).abs() < 1e-5, "{}", all[1]);
    }
}
