//! Contrast themes are not read yet.

/// As `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastColors {
    pub window: u32,
    pub text: u32,
    pub link: u32,
}

/// Always `None`.
pub fn contrast_colors() -> Option<ContrastColors> {
    None
}
