//! Notifications: over D-Bus on Linux, with `osascript` on macOS, which has no
//! buttons and reports no click.

use std::io;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

#[cfg_attr(target_os = "macos", path = "notify/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "notify/linux.rs")]
mod desk;

use desk::Desk;

/// Nothing was written that could be removed.
pub fn forget(_id: &str) -> io::Result<()> {
    Ok(())
}

/// Gets the argument of the button, or an empty one for the notification.
type Clicked = Box<dyn Fn(&str) + Send>;

pub struct Notice {
    pub title: String,
    pub text: String,
    /// A third line, or empty.
    pub detail: String,
    pub sound: bool,
    /// What each button says, and what it hands to `clicked`.
    pub buttons: &'static [(&'static str, &'static str)],
    /// Runs on a thread of its own. It must return quickly and must not panic.
    pub clicked: Clicked,
}

enum Order {
    Show(Notice),
    Clear,
}

/// Shows notifications from a thread of its own. Dropping it takes back all that
/// are still there.
pub struct Notifier {
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
}

impl Notifier {
    /// `id` tells the app apart from others, `name` is what the user reads.
    pub fn new(_id: &str, name: &str) -> Option<Self> {
        let name = name.to_owned();
        let (orders, taken) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("notify".into())
            .spawn(move || {
                // Without it the user only misses notifications.
                let Some(mut desk) = Desk::open(name) else {
                    return;
                };
                for order in taken {
                    match order {
                        Order::Show(notice) => desk.show(notice),
                        Order::Clear => desk.clear(),
                    }
                }
                desk.clear();
            })
            .ok()?;
        Some(Self {
            orders: Some(orders),
            thread: Some(thread),
        })
    }

    pub fn show(&self, notice: Notice) {
        self.order(Order::Show(notice));
    }

    pub fn clear(&self) {
        self.order(Order::Clear);
    }

    fn order(&self, order: Order) {
        if let Some(orders) = &self.orders {
            // Fails if the system offers no notifications.
            let _ = orders.send(order);
        }
    }
}

impl Drop for Notifier {
    fn drop(&mut self) {
        self.orders = None;
        if let Some(thread) = self.thread.take() {
            // A panic there was reported already.
            let _ = thread.join();
        }
    }
}
