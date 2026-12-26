use barre_core::protocol::{
    ConfirmLinks, Density, LockAfter, MarkRead, MotionChoice, RemoteImages, SenderPictures,
    Settings, TextSize, ThemeChoice, UndoSend,
};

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
    ($title:literal, $field:ident) => {
        switch!($title, $field, "")
    };
    ($title:literal, $field:ident, $note:literal) => {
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
    ($title:literal, $field:ident, [$($label:literal => $value:expr),+ $(,)?]) => {
        pick!($title, $field, "", [$($label => $value),+])
    };
    ($title:literal, $field:ident, $note:literal, [$($label:literal => $value:expr),+ $(,)?]) => {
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
    pick!("Theme", theme, [
        "System" => ThemeChoice::System,
        "Light" => ThemeChoice::Light,
        "Dark" => ThemeChoice::Dark,
    ]),
    pick!("Text size", text_size, [
        "Small" => TextSize::Small,
        "Normal" => TextSize::Normal,
        "Large" => TextSize::Large,
        "Largest" => TextSize::Largest,
    ]),
    pick!("Density", density, [
        "Comfortable" => Density::Comfortable,
        "Compact" => Density::Compact,
    ]),
    pick!("Motion", reduce_motion, [
        "System" => MotionChoice::System,
        "Reduced" => MotionChoice::Reduced,
        "Full" => MotionChoice::Full,
    ]),
    switch!("Glass", glass),
];

pub const MAIL: &[Row] = &[
    pick!("Mark as read", mark_read, [
        "At once" => MarkRead::AtOnce,
        "After 2 seconds" => MarkRead::AfterTwoSeconds,
        "After 5 seconds" => MarkRead::AfterFiveSeconds,
        "By hand" => MarkRead::Never,
    ]),
    switch!("Group conversations", conversations),
    pick!("Undo send", undo_send, [
        "Off" => UndoSend::Off,
        "5 seconds" => UndoSend::FiveSeconds,
        "10 seconds" => UndoSend::TenSeconds,
        "30 seconds" => UndoSend::ThirtySeconds,
    ]),
];

pub const NOTIFICATIONS: &[Row] = &[
    switch!("Show sender, subject and text", notification_details),
    switch!("Sound", sound),
    #[cfg(not(target_os = "macos"))]
    switch!(
        "Keep running when closed",
        keep_running,
        "Stays next to the clock."
    ),
    #[cfg(target_os = "macos")]
    switch!(
        "Keep running when closed",
        keep_running,
        "Stays in the Dock."
    ),
    #[cfg(windows)]
    switch!("Start with Windows", start_with_windows),
    #[cfg(not(windows))]
    switch!("Start at sign-in", start_with_windows),
];

pub const PRIVACY: &[Row] = &[
    pick!("Remote images", remote_images, "The sender then knows you read it.", [
        "Ask" => RemoteImages::Ask,
        "Always load" => RemoteImages::Always,
        "Never load" => RemoteImages::Never,
    ]),
    pick!("Company logos", sender_pictures, "Only for mail your provider has checked.", [
        "Well-known" => SenderPictures::WellKnown,
        "All" => SenderPictures::All,
        "Never" => SenderPictures::Never,
    ]),
    switch!("Remove tracking from links", strip_tracking),
    pick!("Ask before opening links", confirm_links, "Risky: the text names another address.", [
        "Always" => ConfirmLinks::Always,
        "Risky only" => ConfirmLinks::Suspicious,
        "Never" => ConfirmLinks::Never,
    ]),
];

/// The app lock itself needs a passphrase, so it is not in the table.
pub const SECURITY: &[Row] = &[
    pick!("Lock after", lock_after, [
        "1 minute" => LockAfter::OneMinute,
        "5 minutes" => LockAfter::FiveMinutes,
        "15 minutes" => LockAfter::FifteenMinutes,
        "1 hour" => LockAfter::OneHour,
    ]),
    #[cfg(windows)]
    switch!("Hide from screen capture", hide_from_capture),
];

pub const ABOUT: &[Row] = &[Row {
    title: "Check for updates",
    note: "",
    control: Control::Switch {
        get: |settings| settings.check_updates.unwrap_or(false),
        set: |settings, on| settings.check_updates = Some(on),
    },
}];

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [&[Row]; 6] = [APPEARANCE, MAIL, NOTIFICATIONS, PRIVACY, SECURITY, ABOUT];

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
