//! The menu at the icon, as `com.canonical.dbusmenu`: Open and Quit.

use barre_i18n::{key, t};
use std::collections::HashMap;

use zbus::interface;
use zbus::zvariant::{OwnedValue, Structure, Value};

use super::{Chosen, TrayEvent};

pub const PATH: &str = "/MenuBar";

const ENTRIES: [(i32, &str, TrayEvent); 2] = [
    (1, key("Open Barre"), TrayEvent::Open),
    (2, key("Quit"), TrayEvent::Quit),
];

type Properties = HashMap<&'static str, Value<'static>>;

pub struct Menu {
    chosen: Chosen,
}

impl Menu {
    pub fn new(chosen: Chosen) -> Self {
        Self { chosen }
    }

    fn click(&self, id: i32, what: &str) {
        let entry = ENTRIES.iter().find(|entry| entry.0 == id);
        if let Some(entry) = entry.filter(|_| what == "clicked") {
            (self.chosen)(entry.2);
        }
    }
}

/// Id 0 is the menu itself.
fn properties(id: i32) -> Properties {
    let mut all = Properties::new();
    match ENTRIES.iter().find(|entry| entry.0 == id) {
        Some(entry) => all.insert("label", Value::from(t(entry.1))),
        None => all.insert("children-display", Value::from("submenu")),
    };
    all
}

#[interface(name = "com.canonical.dbusmenu")]
impl Menu {
    fn get_layout(
        &self,
        parent: i32,
        _depth: i32,
        _names: Vec<String>,
    ) -> (u32, (i32, Properties, Vec<Value<'static>>)) {
        let entries = ENTRIES.iter().filter(|_| parent == 0);
        let children = entries.map(|entry| {
            let none: Vec<Value<'static>> = Vec::new();
            Value::from(Structure::from((entry.0, properties(entry.0), none)))
        });
        (1, (parent, properties(parent), children.collect()))
    }

    fn get_group_properties(&self, ids: Vec<i32>, _names: Vec<String>) -> Vec<(i32, Properties)> {
        ids.into_iter().map(|id| (id, properties(id))).collect()
    }

    fn get_property(&self, id: i32, name: &str) -> zbus::fdo::Result<OwnedValue> {
        let missing = || zbus::fdo::Error::InvalidArgs("no such property".into());
        let value = properties(id).remove(name).ok_or_else(missing)?;
        OwnedValue::try_from(value).map_err(|_| missing())
    }

    fn event(&self, id: i32, what: &str, _data: Value<'_>, _time: u32) {
        self.click(id, what);
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for (id, what, _, _) in events {
            self.click(id, &what);
        }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), Vec::new())
    }

    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }
}
