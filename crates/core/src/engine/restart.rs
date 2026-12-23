use std::time::Instant;

use tokio::task::JoinSet;
use tokio::time::sleep;

use super::account::STABLE;
use crate::sync::Backoff;

/// Starts a task again if it panics. A bug in one account must not silence it
/// for good, but one that comes back each time must not sign in all day either.
pub async fn keep_running<F>(task: impl Fn() -> F, broke: impl Fn())
where
    F: Future<Output = ()> + Send + 'static,
{
    let mut backoff = Backoff::default();
    loop {
        let start = Instant::now();
        // A set, because dropping it also ends what is in it.
        let mut one = JoinSet::new();
        one.spawn(task());
        if matches!(one.join_next().await, Some(Ok(()))) {
            return;
        }
        broke();
        if start.elapsed() > STABLE {
            backoff.reset();
        }
        sleep(backoff.wait()).await;
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_task_that_always_breaks_starts_less_and_less() {
        let starts = Arc::new(AtomicU32::new(0));
        let count = starts.clone();
        let task = move || {
            count.fetch_add(1, Ordering::Relaxed);
            async { panic!("a bug") }
        };
        let _ = tokio::time::timeout(Duration::from_secs(3_600), keep_running(task, || {})).await;
        let starts = starts.load(Ordering::Relaxed);
        assert!((10..25).contains(&starts), "{starts} starts in an hour");
    }
}
