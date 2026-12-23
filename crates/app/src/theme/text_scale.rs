/// How much larger the user wants text everywhere, from the system settings.
/// Read once at the start, so a change needs a restart.
pub fn system_text_scale() -> f32 {
    #[cfg(windows)]
    {
        // The value is missing until the user has moved the slider.
        windows_registry::CURRENT_USER
            .open("Software\\Microsoft\\Accessibility")
            .and_then(|key| key.get_u32("TextScaleFactor"))
            .map_or(1.0, from_percent)
    }
    #[cfg(not(windows))]
    1.0
}

/// Windows offers 100 to 225 percent.
#[cfg_attr(not(windows), allow(dead_code))]
fn from_percent(percent: u32) -> f32 {
    percent.clamp(100, 225) as f32 / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_value_stays_in_the_range_of_the_slider() {
        assert_eq!(from_percent(0), 1.0);
        assert_eq!(from_percent(150), 1.5);
        assert_eq!(from_percent(u32::MAX), 2.25);
    }
}
