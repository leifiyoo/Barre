use std::time::Duration;

/// How long to wait before the next try: 1, 2, 4 and so on up to 300 seconds.
#[derive(Debug, Default)]
pub struct Backoff {
    failures: u32,
}

impl Backoff {
    const LONGEST: u64 = 300;

    pub fn wait(&mut self) -> Duration {
        let seconds = 1_u64.checked_shl(self.failures).unwrap_or(Self::LONGEST);
        self.failures = self.failures.saturating_add(1);
        Duration::from_secs(seconds.clamp(1, Self::LONGEST))
    }

    pub fn reset(&mut self) {
        self.failures = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_wait_is_twice_as_long_up_to_five_minutes() {
        let mut backoff = Backoff::default();
        let waits: Vec<_> = (0..100).map(|_| backoff.wait().as_secs()).collect();
        assert_eq!(waits[..10], [1, 2, 4, 8, 16, 32, 64, 128, 256, 300]);
        assert!(waits[10..].iter().all(|wait| *wait == 300));
        backoff.reset();
        assert_eq!(backoff.wait().as_secs(), 1);
    }
}
