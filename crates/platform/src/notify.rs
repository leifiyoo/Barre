//! Notifications of Windows.

use barre_i18n::t;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::{fs, io};

use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::TypedEventHandler;
use windows::UI::Notifications::{
    ToastActivatedEventArgs, ToastNotification, ToastNotificationManager, ToastNotifier,
};
use windows::core::{HSTRING, IInspectable, Interface, Ref, h};
use windows_registry::CURRENT_USER;

use crate::mail_app::unless_missing;

/// Windows reports a click only as long as Barre keeps the notification.
const KEPT: usize = 20;

/// Where Windows finds the name of an app without an installer entry.
const APPS: &str = "Software\\Classes\\AppUserModelId";

/// Only macOS says whether the user turned them off.
pub fn blocked() -> bool {
    false
}

pub fn open_settings() {}

/// Removes what `Notifier::new` wrote.
pub fn forget(id: &str) -> io::Result<()> {
    let removed = CURRENT_USER.remove_tree(format!("{APPS}\\{id}"));
    unless_missing(removed).map_err(|error| io::Error::other(error.message()))
}

/// Windows reads the picture beside the name from a file: where it goes, and its
/// PNG.
pub type Icon = (PathBuf, &'static [u8]);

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
    /// Runs on a thread of Windows. It must return quickly and must not panic.
    pub clicked: Clicked,
}

enum Order {
    Show(Notice),
    Clear,
}

/// Shows notifications from a thread of its own, because Windows can take a
/// while. Dropping it takes back all that are still there.
pub struct Notifier {
    orders: Option<Sender<Order>>,
    thread: Option<JoinHandle<()>>,
}

impl Notifier {
    /// `id` tells the app apart from others, `name` is what the user reads.
    pub fn new(id: &str, name: &str, icon: Option<Icon>) -> Option<Self> {
        let (id, name) = (id.to_owned(), name.to_owned());
        let (orders, taken) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("notify".into())
            .spawn(move || {
                // Without it the user only misses notifications.
                let Ok(mut desk) = Desk::open(&id, &name, icon) else {
                    return;
                };
                for order in taken {
                    let _ = match order {
                        Order::Show(notice) => desk.show(notice),
                        Order::Clear => desk.clear(),
                    };
                }
                let _ = desk.clear();
            })
            .ok()?;
        Some(Self {
            orders: Some(orders),
            thread: Some(thread),
        })
    }

    /// Windows asks nobody.
    pub fn ask(&self) {}

    pub fn show(&self, notice: Notice) {
        self.order(Order::Show(notice));
    }

    /// Takes back all notifications, also those that Windows collects.
    pub fn clear(&self) {
        self.order(Order::Clear);
    }

    fn order(&self, order: Order) {
        if let Some(orders) = &self.orders {
            // Fails if Windows offers no notifications.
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

struct Desk {
    id: HSTRING,
    notifier: ToastNotifier,
    shown: VecDeque<ToastNotification>,
}

impl Desk {
    fn open(id: &str, name: &str, icon: Option<Icon>) -> windows::core::Result<Self> {
        // An app without a shortcut in the start menu is known only by this.
        let key = CURRENT_USER.create(format!("{APPS}\\{id}"))?;
        key.set_string("DisplayName", name)?;
        // Without it, Windows draws a sign for any program.
        if let Some((file, png)) = icon
            && write(&file, png).is_ok()
            && let Some(file) = file.to_str()
        {
            key.set_string("IconUri", file)?;
        }
        let id = HSTRING::from(id);
        Ok(Self {
            notifier: ToastNotificationManager::CreateToastNotifierWithId(&id)?,
            id,
            shown: VecDeque::new(),
        })
    }

    fn show(&mut self, notice: Notice) -> windows::core::Result<()> {
        let toast = toast(notice)?;
        self.notifier.Show(&toast)?;
        self.shown.push_back(toast);
        if self.shown.len() > KEPT {
            self.shown.pop_front();
        }
        Ok(())
    }

    fn clear(&mut self) -> windows::core::Result<()> {
        self.shown.clear();
        ToastNotificationManager::History()?.ClearWithId(&self.id)
    }
}

fn toast(notice: Notice) -> windows::core::Result<ToastNotification> {
    let toast = ToastNotification::CreateToastNotification(&content(&notice)?)?;
    let clicked = notice.clicked;
    toast.Activated(&TypedEventHandler::new(
        move |_, args: Ref<'_, IInspectable>| {
            let args = args.as_ref();
            let button = args.and_then(|args| args.cast::<ToastActivatedEventArgs>().ok());
            let button = button.and_then(|args| args.Arguments().ok());
            clicked(
                &button
                    .map(|button| button.to_string_lossy())
                    .unwrap_or_default(),
            );
            Ok(())
        },
    ))?;
    Ok(toast)
}

fn write(file: &Path, png: &[u8]) -> io::Result<()> {
    if fs::read(file).is_ok_and(|old| old == png) {
        return Ok(());
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, png)
}

/// Text goes in as text, so nothing in a subject can become a button or a
/// picture from the web.
fn content(notice: &Notice) -> windows::core::Result<XmlDocument> {
    let xml = XmlDocument::new()?;
    xml.LoadXml(h!(
        "<toast><visual><binding template=\"ToastGeneric\"/></visual></toast>"
    ))?;
    let binding = xml.GetElementsByTagName(h!("binding"))?.Item(0)?;
    let lines = [&notice.title, &notice.text, &notice.detail];
    for text in lines.into_iter().filter(|text| !text.is_empty()) {
        let line = xml.CreateElement(h!("text"))?;
        line.AppendChild(&xml.CreateTextNode(&HSTRING::from(text.as_str()))?)?;
        binding.AppendChild(&line)?;
    }
    if !notice.buttons.is_empty() {
        let actions = xml.CreateElement(h!("actions"))?;
        for (label, argument) in notice.buttons {
            let button = xml.CreateElement(h!("action"))?;
            button.SetAttribute(h!("content"), &HSTRING::from(t(label)))?;
            button.SetAttribute(h!("arguments"), &HSTRING::from(*argument))?;
            actions.AppendChild(&button)?;
        }
        xml.DocumentElement()?.AppendChild(&actions)?;
    }
    if !notice.sound {
        let audio = xml.CreateElement(h!("audio"))?;
        audio.SetAttribute(h!("silent"), h!("true"))?;
        xml.DocumentElement()?.AppendChild(&audio)?;
    }
    Ok(xml)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(text: &str, sound: bool) -> Notice {
        Notice {
            title: "Mia".into(),
            text: text.into(),
            detail: String::new(),
            sound,
            buttons: &[],
            clicked: Box::new(|_| {}),
        }
    }

    #[test]
    fn a_subject_stays_text() {
        let hostile = "</text><image src=\"https://example.com/\"/>&\u{1F469}";
        let xml = content(&notice(hostile, false)).unwrap();
        let read = xml.GetElementsByTagName(h!("text")).unwrap();
        assert_eq!(read.Length().unwrap(), 2);
        let text = read.Item(1).unwrap().InnerText().unwrap();
        assert_eq!(text.to_string_lossy(), hostile);
        let pictures = xml.GetElementsByTagName(h!("image")).unwrap();
        assert_eq!(pictures.Length().unwrap(), 0);
        let whole = xml.GetXml().unwrap().to_string_lossy();
        assert!(whole.contains("silent=\"true\""), "{whole}");
        let loud = content(&notice("Hi", true)).unwrap();
        assert!(!loud.GetXml().unwrap().to_string_lossy().contains("audio"));
    }

    #[test]
    fn the_start_of_the_mail_is_a_third_line() {
        let mut with = notice("Lunch", true);
        with.detail = "Are you free at noon?".into();
        let read = content(&with).unwrap();
        let read = read.GetElementsByTagName(h!("text")).unwrap();
        assert_eq!(read.Length().unwrap(), 3);
        let third = read.Item(2).unwrap().InnerText().unwrap();
        assert_eq!(third.to_string_lossy(), "Are you free at noon?");
    }

    /// Goes straight to the notification centre and is gone at once.
    #[test]
    #[ignore = "Windows must offer notifications, and it writes to the registry"]
    fn windows_takes_it_and_gives_it_back() {
        let id = "Barre.Test";
        let mut desk = Desk::open(id, "Barre test", None).unwrap();
        let toast = toast(notice("From a test", false)).unwrap();
        toast.SetSuppressPopup(true).unwrap();
        desk.notifier.Show(&toast).unwrap();
        desk.shown.push_back(toast);
        desk.clear().unwrap();
        forget(id).unwrap();
        forget(id).unwrap();
    }
}
