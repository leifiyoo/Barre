//! The colors of a contrast theme of Windows.

use windows::Win32::Graphics::Gdi::{
    COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::WindowsAndMessaging::{
    SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

/// As `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastColors {
    pub window: u32,
    pub text: u32,
    pub link: u32,
}

/// `None` unless the user chose a contrast theme.
pub fn contrast_colors() -> Option<ContrastColors> {
    let size = size_of::<HIGHCONTRASTW>() as u32;
    let mut state = HIGHCONTRASTW {
        cbSize: size,
        ..Default::default()
    };
    // SAFETY: Windows writes into `state`, which has the size that it is told
    // and outlives the call. The name in it belongs to Windows and is not read.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            size,
            Some((&raw mut state).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    (asked.is_ok() && state.dwFlags.contains(HCF_HIGHCONTRASTON)).then(|| ContrastColors {
        window: color(COLOR_WINDOW),
        text: color(COLOR_WINDOWTEXT),
        link: color(COLOR_HOTLIGHT),
    })
}

fn color(which: SYS_COLOR_INDEX) -> u32 {
    // SAFETY: it only takes a number and gives one back.
    from_windows(unsafe { GetSysColor(which) })
}

/// Windows has red in the lowest byte.
fn from_windows(color: u32) -> u32 {
    let [red, green, blue, _] = color.to_le_bytes();
    u32::from_be_bytes([0, red, green, blue])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_stays_red() {
        assert_eq!(from_windows(0x0000_00FF), 0xFF_0000);
        assert_eq!(from_windows(0x0012_3456), 0x56_3412);
    }

    #[test]
    fn asking_works_whatever_the_user_chose() {
        if let Some(colors) = contrast_colors() {
            assert_ne!(colors.window, colors.text);
        }
    }
}
