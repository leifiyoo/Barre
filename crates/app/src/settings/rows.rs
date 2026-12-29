use barre_core::protocol::{
    ConfirmLinks, Density, LockAfter, MarkRead, MotionChoice, RemoteImages, SenderPictures,
    Settings, TextSize, ThemeChoice, UndoSend,
};
use barre_i18n::key;

/// A setting with a title on the left and its value on the right.
pub struct Row {
    pub title: &'static str,
    /// What the title cannot say. Mostly empty.
    pub note: &'static str,
    pub control: Control,
}

#[derive(Clone, Copy)]
pub enum Control {
    Switch {
        get: fn(&Settings) -> bool,
        set: fn(&mut Settings, bool),
    },
    /// One of a few values, by their place in `options`.
    Pick {
        options: &'static [&'static str],
        get: fn(&Settings) -> usize,
        set: fn(&mut Settings, usize),
    },
}

macro_rules! switch {
    ($title:expr, $field:ident) => {
        switch!($title, $field, "")
    };
    ($title:expr, $field:ident, $note:expr) => {
        Row {
            title: $title,
            note: $note,
            control: Control::Switch {
                get: |settings| settings.$field,
                set: |settings, on| settings.$field = on,
            },
        }
    };
}

macro_rules! pick {
    ($title:expr, $field:ident, [$($label:expr => $value:expr),+ $(,)?]) => {
        pick!($title, $field, "", [$($label => $value),+])
    };
    ($title:expr, $field:ident, $note:expr, [$($label:expr => $value:expr),+ $(,)?]) => {
        Row {
            title: $title,
            note: $note,
            control: Control::Pick {
                options: &[$($label),+],
                get: |settings| {
                    let all = [$($value),+];
                    all.iter().position(|value| *value == settings.$field).unwrap_or(0)
                },
                set: |settings, place| {
                    if let Some(value) = [$($value),+].get(place) {
                        settings.$field = *value;
                    }
                },
            },
        }
    };
}

pub const APPEARANCE: &[Row] = &[
    pick!(key("Theme"), theme, [
        key("System") => ThemeChoice::System,
        key("Light") => ThemeChoice::Light,
        key("Dark") => ThemeChoice::Dark,
    ]),
    pick!(key("Text size"), text_size, [
        key("Small") => TextSize::Small,
        key("Normal") => TextSize::Normal,
        key("Large") => TextSize::Large,
        key("Largest") => TextSize::Largest,
    ]),
    pick!(key("Density"), density, [
        key("Comfortable") => Density::Comfortable,
        key("Compact") => Density::Compact,
    ]),
    pick!(key("Motion"), reduce_motion, [
        key("System") => MotionChoice::System,
        key("Reduced") => MotionChoice::Reduced,
        key("Full") => MotionChoice::Full,
    ]),
    switch!(key("Glass"), glass),
];

pub const MAIL: &[Row] = &[
    pick!(key("Mark as read"), mark_read, [
        key("At once") => MarkRead::AtOnce,
        key("After 2 seconds") => MarkRead::AfterTwoSeconds,
        key("After 5 seconds") => MarkRead::AfterFiveSeconds,
        key("By hand") => MarkRead::Never,
    ]),
    switch!(key("Group conversations"), conversations),
    pick!(key("Undo send"), undo_send, [
        key("Off") => UndoSend::Off,
        key("5 seconds") => UndoSend::FiveSeconds,
        key("10 seconds") => UndoSend::TenSeconds,
        key("30 seconds") => UndoSend::ThirtySeconds,
    ]),
];

pub const NOTIFICATIONS: &[Row] = &[
    switch!(key("Show sender, subject and text"), notification_details),
    switch!(key("Sound"), sound),
    #[cfg(not(target_os = "macos"))]
    switch!(
        key("Keep running when closed"),
        keep_running,
        key("Stays next to the clock.")
    ),
    #[cfg(target_os = "macos")]
    switch!(
        key("Keep running when closed"),
        keep_running,
        key("Stays in the Dock.")
    ),
    #[cfg(windows)]
    switch!(key("Start with Windows"), start_with_windows),
    #[cfg(not(windows))]
    switch!(key("Start at sign-in"), start_with_windows),
];

pub const PRIVACY: &[Row] = &[
    pick!(key("Remote images"), remote_images, key("The sender then knows you read it."), [
        key("Ask") => RemoteImages::Ask,
        key("Always load") => RemoteImages::Always,
        key("Never load") => RemoteImages::Never,
    ]),
    pick!(key("Company logos"), sender_pictures, key("Only for mail your provider has checked."), [
        key("Well-known") => SenderPictures::WellKnown,
        key("All") => SenderPictures::All,
        key("Never") => SenderPictures::Never,
    ]),
    switch!(key("Remove tracking from links"), strip_tracking),
    pick!(key("Ask before opening links"), confirm_links, key("Risky: the text names another address."), [
        key("Always") => ConfirmLinks::Always,
        key("Risky only") => ConfirmLinks::Suspicious,
        key("Never") => ConfirmLinks::Never,
    ]),
];

/// Only in builds that know where to report.
pub const STATISTICS: &[Row] = &[Row {
    title: key("Anonymous statistics"),
    note: key("Version, system, language and country, once a day."),
    control: Control::Switch {
        get: |settings| settings.share_statistics == Some(true),
        set: |settings, on| settings.share_statistics = Some(on),
    },
}];

/// The app lock itself needs a passphrase, so it is not in the table.
pub const SECURITY: &[Row] = &[
    pick!(key("Lock after"), lock_after, [
        key("1 minute") => LockAfter::OneMinute,
        key("5 minutes") => LockAfter::FiveMinutes,
        key("15 minutes") => LockAfter::FifteenMinutes,
        key("1 hour") => LockAfter::OneHour,
    ]),
    #[cfg(windows)]
    switch!(key("Hide from screen capture"), hide_from_capture),
];

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [&[Row]; 6] = [
        APPEARANCE,
        MAIL,
        NOTIFICATIONS,
        PRIVACY,
        SECURITY,
        STATISTICS,
    ];

    /// The names of the fields that differ.
    fn changed(settings: &Settings) -> Vec<String> {
        let as_map = |settings: &Settings| {
            let value = serde_json::to_value(settings).unwrap();
            value.as_object().unwrap().clone()
        };
        let before = as_map(&Settings::default());
        let after = as_map(settings);
        let differs = after
            .into_iter()
            .filter(|(key, value)| before[key] != *value);
        differs.map(|(key, _)| key).collect()
    }

    #[test]
    fn every_settings_row_changes_one_field() {
        let mut seen = Vec::new();
        for row in ALL.into_iter().flatten() {
            let mut settings = Settings::default();
            match row.control {
                Control::Switch { get, set } => {
                    let on = get(&settings);
                    set(&mut settings, !on);
                    assert_eq!(get(&settings), !on, "{}", row.title);
                }
                Control::Pick { options, get, set } => {
                    let first = get(&settings);

                    let mut last = 0;
                    for place in (0..options.len()).filter(|place| *place != first) {
                        set(&mut settings, place);
                        assert_eq!(get(&settings), place, "{}", row.title);
                        last = place;
                    }
                    set(&mut settings, options.len());
                    assert_eq!(get(&settings), last, "{}", row.title);
                }
            }
            let fields = changed(&settings);
            assert_eq!(fields.len(), 1, "{}: {fields:?}", row.title);
            seen.extend(fields);
        }
        let rows = seen.len();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), rows, "two rows change the same field");
    }

    #[test]
    fn the_row_shows_the_default_of_the_design() {
        let settings = Settings::default();
        let shown = |title: &str| {
            let mut rows = ALL.into_iter().flatten();
            match rows.find(|row| row.title == title).unwrap().control {
                Control::Pick { options, get, .. } => options[get(&settings)],
                Control::Switch { get, .. } => ["Off", "On"][usize::from(get(&settings))],
            }
        };
        assert_eq!(shown("Remote images"), "Ask");
        assert_eq!(shown("Ask before opening links"), "Risky only");
        assert_eq!(shown("Undo send"), "10 seconds");
        assert_eq!(shown("Lock after"), "5 minutes");
        assert_eq!(shown("Show sender, subject and text"), "On");
        #[cfg(windows)]
        assert_eq!(shown("Keep running when closed"), "On");
        #[cfg(windows)]
        assert_eq!(shown("Start with Windows"), "Off");
    }
}
