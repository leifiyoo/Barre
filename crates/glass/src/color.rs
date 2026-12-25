//! The color matrices of the glass.

/// Rows of red, green, blue and what is added.
pub type Matrix = [[f32; 4]; 3];

const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// Maps brightness to `black..white`, scales the color in it and lays a veil of
/// white over the result.
pub fn tone_matrix(white: f32, black: f32, saturation: f32, veil: f32) -> Matrix {
    let keep = 1.0 - veil;
    let mut matrix = Matrix::default();
    for (row, line) in matrix.iter_mut().enumerate() {
        for (column, weight) in LUMA.into_iter().enumerate() {
            let own = if row == column { saturation } else { 0.0 };
            line[column] = keep * (weight * (white - black - saturation) + own);
        }
        line[3] = keep * black + veil;
    }
    matrix
}

/// How tinted glass colors what is behind it: the tint, deeper over dark content on
/// light glass and paler over light content on dark glass.
pub fn tint_matrix(color: [f32; 3], dark: bool) -> Matrix {
    let mut matrix = Matrix::default();
    let (low, high) = range(color);
    if high - low < 1.0 / 512.0 {
        let white = (high + (1.0 - high) * 0.8).max(1.0 / 256.0);
        let black = (high * 0.2).min(255.0 / 256.0);
        for (row, line) in matrix.iter_mut().enumerate() {
            line[row] = 0.25 / white / (1.0 - black);
            line[3] = (0.75 * high / white + 1.0 - 1.0 / white) / (1.0 - black);
        }
        return matrix;
    }
    // One color for what is dark behind the glass, one for what is light, and a line
    // through them.
    let from = 0.15;
    let to = if dark { 0.75 } else { 1.0 };
    let (deep, pale) = match dark {
        true => (color, shifted(color, 0.95, 1.1)),
        false => (
            shifted(color, 1.2, 0.6).map(|one| one.clamp(0.0, 1.0)),
            color,
        ),
    };
    for (line, (deep, pale)) in matrix.iter_mut().zip(deep.into_iter().zip(pale)) {
        let slope = (pale - deep) / (to - from);
        for (cell, weight) in line.iter_mut().zip(LUMA) {
            *cell = slope * weight;
        }
        line[3] = deep - slope * from;
    }
    matrix
}

fn range(color: [f32; 3]) -> (f32, f32) {
    let [red, green, blue] = color;
    (red.min(green).min(blue), red.max(green).max(blue))
}

/// A color made more or less vivid and light.
fn shifted(color: [f32; 3], vividness: f32, lightness: f32) -> [f32; 3] {
    let (low, high) = range(color);
    let light = (high + low) / 2.0;
    let room = |at: f32| 1.0 - (2.0 * at - 1.0).abs();
    let goal = light * lightness;
    let scale = vividness * room(goal) / room(light).max(1e-6);
    color.map(|channel| goal + (channel - light) * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(matrix: &Matrix, color: [f32; 3]) -> [f32; 3] {
        matrix.map(|[red, green, blue, bias]| {
            red * color[0] + green * color[1] + blue * color[2] + bias
        })
    }

    fn near(one: [f32; 3], other: [f32; 3]) -> bool {
        one.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-4)
    }

    #[test]
    fn a_plain_tone_changes_nothing() {
        let matrix = tone_matrix(1.0, 0.0, 1.0, 0.0);
        assert!(near(apply(&matrix, [0.2, 0.5, 0.9]), [0.2, 0.5, 0.9]));
    }

    #[test]
    fn a_tone_maps_black_and_white() {
        let matrix = tone_matrix(0.9, 0.3, 1.2, 0.0);
        assert!(near(apply(&matrix, [0.0; 3]), [0.3; 3]));
        assert!(near(apply(&matrix, [1.0; 3]), [0.9; 3]));
    }

    #[test]
    fn a_tint_is_itself_over_white_on_light_glass() {
        let blue = [0.0, 0.45, 0.82];
        assert!(near(apply(&tint_matrix(blue, false), [1.0; 3]), blue));
        assert!(near(apply(&tint_matrix(blue, true), [0.15; 3]), blue));
    }
}
