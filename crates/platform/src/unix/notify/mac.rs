//! Through Notification Center, so that they carry the name and the icon of Barre
//! and macOS asks for Barre. A Barre that does not run from its package, as with
//! `cargo run`, cannot use it and goes through `osascript`.

use barre_i18n::t;
use std::collections::VecDeque;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_foundation::{NSArray, NSBundle, NSError, NSSet, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
    UNNotificationAction, UNNotificationActionOptions, UNNotificationCategory,
    UNNotificationCategoryOptions, UNNotificationPresentationOptions, UNNotificationRequest,
    UNNotificationResponse, UNNotificationSettings, UNNotificationSound, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

use super::{Clicked, Notice};

/// More can be in Notification Center, but a click on an older one only opens
/// Barre.
const REMEMBERED: usize = 64;
/// The category of a notification with buttons.
const WITH_BUTTONS: &str = "mail";
/// What macOS calls a click on the notification itself.
const ITSELF: &str = "com.apple.UNNotificationDefaultActionIdentifier";

/// What to run for the notifications that are up.
static CLICKS: Mutex<VecDeque<(String, Clicked)>> = Mutex::new(VecDeque::new());
/// Notification Center refused Barre as such, which is not the same as the user
/// saying no.
static REFUSED: AtomicBool = AtomicBool::new(false);

define_class!(
    // SAFETY: `NSObject` has no rules for subclasses, and this one has no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "BarreNotificationDelegate"]
    struct Delegate;

    // SAFETY: it adds nothing to the protocol of `NSObject`.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the methods have the types that the protocol gives them.
    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        /// Also shown while Barre is in front, which macOS would otherwise not do.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let show = UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound;
            done.call((show,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn received(
            &self,
            _: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            let id = response.notification().request().identifier().to_string();
            let chosen = response.actionIdentifier().to_string();
            let button = if chosen == ITSELF { "" } else { &chosen };
            let clicks = CLICKS.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, clicked)) = clicks.iter().find(|(one, _)| *one == id) {
                clicked(button);
            }
            done.call(());
        }
    }
);

/// `None` outside of an app package, where asking for the center ends the program.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    NSBundle::mainBundle().bundleIdentifier()?;
    Some(UNUserNotificationCenter::currentNotificationCenter())
}

pub struct Desk {
    /// The center only holds it weakly, so it lives here.
    _delegate: Option<Retained<Delegate>>,
    asked: bool,
    sent: u64,
}

impl Desk {
    pub fn open(_name: String) -> Option<Self> {
        let delegate = center().map(|center| {
            // SAFETY: `init` of `NSObject` takes a fresh object of the class.
            let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(), init] };
            center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            delegate
        });
        Some(Self {
            _delegate: delegate,
            asked: false,
            sent: 0,
        })
    }

    /// The question of macOS, once. Later calls change nothing.
    pub fn ask(&mut self) {
        if std::mem::replace(&mut self.asked, true) {
            return;
        }
        let Some(center) = center() else {
            return;
        };
        let answered = RcBlock::new(|_: Bool, error: *mut NSError| {
            // A no of the user comes without an error.
            if !error.is_null() {
                REFUSED.store(true, Ordering::Relaxed);
            }
        });
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &answered,
        );
    }

    pub fn show(&mut self, notice: Notice) {
        self.ask();
        match center() {
            Some(center) if !REFUSED.load(Ordering::Relaxed) => self.post(&center, notice),
            _ => script(notice),
        }
    }

    fn post(&mut self, center: &UNUserNotificationCenter, notice: Notice) {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&notice.title));
        content.setBody(&NSString::from_str(&body(&notice)));
        if notice.sound {
            content.setSound(Some(&UNNotificationSound::defaultSound()));
        }
        if !notice.buttons.is_empty() {
            offer(center, notice.buttons);
            content.setCategoryIdentifier(&NSString::from_str(WITH_BUTTONS));
        }
        self.sent += 1;
        let id = format!("barre-{}", self.sent);
        {
            let mut clicks = CLICKS.lock().unwrap_or_else(PoisonError::into_inner);
            if clicks.len() >= REMEMBERED {
                clicks.pop_front();
            }
            clicks.push_back((id.clone(), notice.clicked));
        }
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&id),
            &content,
            None,
        );
        center.addNotificationRequest_withCompletionHandler(&request, None);
    }

    pub fn clear(&mut self) {
        if let Some(center) = center() {
            center.removeAllPendingNotificationRequests();
            center.removeAllDeliveredNotifications();
        }
        CLICKS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

/// The buttons under a notification of mail.
fn offer(center: &UNUserNotificationCenter, buttons: &[(&'static str, &str)]) {
    let actions: Vec<_> = buttons
        .iter()
        .map(|(says, value)| {
            UNNotificationAction::actionWithIdentifier_title_options(
                &NSString::from_str(value),
                &NSString::from_str(t(says)),
                UNNotificationActionOptions::empty(),
            )
        })
        .collect();
    let category = UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
        &NSString::from_str(WITH_BUTTONS),
        &NSArray::from_retained_slice(&actions),
        &NSArray::new(),
        UNNotificationCategoryOptions::empty(),
    );
    center.setNotificationCategories(&NSSet::from_retained_slice(&[category]));
}

fn body(notice: &Notice) -> String {
    match notice.detail.is_empty() {
        true => notice.text.clone(),
        false => format!("{}\n{}", notice.text, notice.detail),
    }
}

/// The texts go in as arguments, never as part of the script, so nothing in a
/// subject can run.
fn script(notice: Notice) {
    let text = body(&notice);
    let sound = if notice.sound {
        " sound name \"default\""
    } else {
        ""
    };
    let show = format!("display notification (item 2 of argv) with title (item 1 of argv){sound}");
    let mut command = Command::new("/usr/bin/osascript");
    command.args(["-e", "on run argv", "-e", &show, "-e", "end run", "--"]);
    // Waits, so that no dead process stays behind.
    let _ = command.args([notice.title, text]).status();
}

/// True if the user said no. Waits a moment for the answer of the system.
pub fn blocked() -> bool {
    let Some(center) = center() else {
        return false;
    };
    let (told, said) = mpsc::channel();
    let answered = RcBlock::new(move |settings: std::ptr::NonNull<UNNotificationSettings>| {
        // SAFETY: the system passes settings that live through the call.
        let settings = unsafe { settings.as_ref() };
        // Fails only if nobody waits any more.
        let _ = told.send(settings.authorizationStatus() == UNAuthorizationStatus::Denied);
    });
    center.getNotificationSettingsWithCompletionHandler(&answered);
    said.recv_timeout(Duration::from_secs(2)).unwrap_or(false)
}

/// The page of System Settings where the user can allow them.
pub fn open_settings() {
    let page = "x-apple.systempreferences:com.apple.Notifications-Settings.extension\
                ?id=app.barre.Barre";
    if let Ok(mut opened) = Command::new("/usr/bin/open").arg(page).spawn() {
        // Without the wait, a dead process stays behind.
        std::thread::spawn(move || opened.wait());
    }
}
