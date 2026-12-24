//! How long nobody touched the mouse or the keyboard.

use std::time::Duration;

use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

/// Zero if Windows does not say.
pub fn idle_time() -> Duration {
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: `last` is valid for writing and holds its own size.
    if !unsafe { GetLastInputInfo(&mut last) }.as_bool() {
        return Duration::ZERO;
    }
    // SAFETY: it takes nothing and only reads a counter.
    let now = unsafe { GetTickCount() };
    since(last.dwTime, now)
}

/// Both are milliseconds in 32 bits, which start again after 49 days.
fn since(last: u32, now: u32) -> Duration {
    Duration::from_millis(now.wrapping_sub(last).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_may_start_again_in_between() {
        assert_eq!(since(1_000, 61_000), Duration::from_secs(60));
        assert_eq!(since(u32::MAX - 999, 1_000), Duration::from_secs(2));
    }

    #[test]
    fn windows_answers() {
        // More would mean that the two times do not belong together.
        assert!(idle_time() < Duration::from_secs(60 * 60 * 24 * 40));
    }
}
