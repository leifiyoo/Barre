//! Locks when nobody is there any more.

use std::time::Duration;

use barre_core::protocol::Settings;
use gpui::{AsyncWindowContext, Context, Task, WeakEntity, Window};

use crate::shell::Shell;

/// How often to look whether somebody is there. A lock comes at most this late.
const LOOK: Duration = Duration::from_secs(5);

/// Whether nobody touched the computer for as long as the user allows.
fn is_over(settings: &Settings, idle: Duration) -> bool {
    settings.app_lock && idle >= settings.lock_after.time()
}

/// Runs as long as the window has it.
pub struct AutoLock {
    _idle: Task<()>,
    _session: Task<()>,
}

impl AutoLock {
    /// `idle` tells how long nobody touched the computer.
    pub fn start(idle: fn() -> Duration, window: &Window, cx: &Context<Shell>) -> Self {
        Self {
            _idle: cx.spawn_in(window, async move |shell, cx| {
                loop {
                    cx.background_executor().timer(LOOK).await;
                    if !lock_if(&shell, cx, |settings| is_over(settings, idle())) {
                        return;
                    }
                }
            }),
            _session: cx.spawn_in(window, async move |shell, cx| {
                // Tests must not depend on what Windows does meanwhile.
                if cfg!(test) {
                    return;
                }
                let (tell, told) = async_channel::bounded(1);
                // Full means that a lock is on its way already.
                let watch = barre_platform::session::on_session_lock(move || {
                    let _ = tell.try_send(());
                });
                if watch.is_none() {
                    // The idle time still locks.
                    barre_core::log::note("Windows does not tell when it locks");
                }
                while told.recv().await.is_ok() {
                    if !lock_if(&shell, cx, |settings| settings.app_lock) {
                        return;
                    }
                }
            }),
        }
    }
}

/// False if the window is gone.
fn lock_if(
    shell: &WeakEntity<Shell>,
    cx: &mut AsyncWindowContext,
    when: impl FnOnce(&Settings) -> bool,
) -> bool {
    let done = shell.update_in(cx, |shell, window, cx| {
        shell.lock_when(when, window, cx);
    });
    done.is_ok()
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::LockAfter;

    use super::*;

    #[test]
    fn only_the_set_time_locks_and_only_with_a_passphrase() {
        let mut settings = Settings {
            app_lock: true,
            ..Settings::default()
        };
        let minutes = |minutes: u64| Duration::from_secs(minutes * 60);
        for (after, time) in [
            (LockAfter::OneMinute, 1),
            (LockAfter::FiveMinutes, 5),
            (LockAfter::FifteenMinutes, 15),
            (LockAfter::OneHour, 60),
        ] {
            settings.lock_after = after;
            assert!(is_over(&settings, minutes(time)));
            assert!(!is_over(&settings, minutes(time) - LOOK));
        }
        settings.app_lock = false;
        assert!(!is_over(&settings, minutes(600)));
    }
}
