//! `Ctrl K`: one field that finds mail, people, folders and actions.

mod links;
mod rank;
#[cfg(test)]
mod tests;

use barre_core::mime::Link;
use barre_core::protocol::{Command, FolderId, MessageId, Row, View};
use barre_i18n::{key, t, tf};
use gpui::prelude::FluentBuilder;
use gpui::{
    Action, AppContext, Context, Entity, EventEmitter, FontWeight, IntoElement, ParentElement,
    Render, SharedString, Styled, Subscription, Window, div, px,
};
use gpui_component::command::{Command as Palette, CommandGroup, CommandItem, CommandState};
use gpui_component::{Icon, h_flex};

use crate::keys;
use crate::list::one_line;
use crate::model::Model;
use crate::sidebar::folder_icon;
use crate::snooze::Choice;
use crate::theme::{ActiveLook, IconName};
use crate::ui::short_host;
use rank::best;

/// What a result does.
#[derive(Clone)]
pub enum Target {
    Action(fn() -> Box<dyn Action>),
    Show(View),
    Open(MessageId),
    /// Puts the open or marked mail there.
    MoveTo(FolderId),
    /// Asks first where a click would.
    Link(Link),
}

#[derive(Clone)]
struct Found {
    icon: IconName,
    text: SharedString,
    /// Quiet text behind it.
    more: SharedString,
    target: Target,
}

pub struct CommandSearch {
    model: Entity<Model>,
    state: Entity<CommandState>,
    query: String,
    groups: Vec<(&'static str, Vec<Found>)>,
    _model: Subscription,
}

pub struct Chosen(pub Target);

impl EventEmitter<Chosen> for CommandSearch {}

/// Name, shortcut, icon, whether it needs an open message, and the action.
type Entry = (
    &'static str,
    &'static str,
    IconName,
    bool,
    fn() -> Box<dyn Action>,
);

const ACTIONS: [Entry; 19] = [
    (key("New mail"), "C", IconName::Write, false, || {
        Box::new(keys::Write)
    }),
    (key("Reply"), "R", IconName::Reply, true, || {
        Box::new(keys::Reply)
    }),
    (key("Reply all"), "A", IconName::ReplyAll, true, || {
        Box::new(keys::ReplyAll)
    }),
    (key("Forward"), "F", IconName::Forward, true, || {
        Box::new(keys::Forward)
    }),
    (
        key("Print or save as PDF"),
        key("Ctrl P"),
        IconName::File,
        true,
        || Box::new(keys::Print),
    ),
    (key("Archive"), "E", IconName::Archive, true, || {
        Box::new(keys::Archive)
    }),
    (key("Delete"), key("Del"), IconName::Trash, true, || {
        Box::new(keys::Delete)
    }),
    (key("Move to spam"), "!", IconName::Spam, true, || {
        Box::new(keys::Spam)
    }),
    (key("Pin"), "S", IconName::Flag, true, || {
        Box::new(keys::ToggleFlag)
    }),
    (
        key("Mark as read or unread"),
        "U",
        IconName::Mail,
        true,
        || Box::new(keys::ToggleRead),
    ),
    (
        key("Look for new mail"),
        "F5",
        IconName::Refresh,
        false,
        || Box::new(keys::Refresh),
    ),
    (
        key("Settings"),
        key("Ctrl ,"),
        IconName::Settings,
        false,
        || Box::new(keys::OpenSettings),
    ),
    (key("Newsletters"), "", IconName::Tray, false, || {
        Box::new(keys::OpenNewsletters)
    }),
    (
        key("Play the opening animation"),
        "",
        IconName::Info,
        false,
        || Box::new(keys::ShowWelcome),
    ),
    (key("Lock"), key("Ctrl L"), IconName::Lock, false, || {
        Box::new(keys::Lock)
    }),
    (
        key("Remind me today, 18:00"),
        "",
        IconName::Clock,
        true,
        || {
            Box::new(keys::Snooze {
                choice: Choice::LaterToday,
            })
        },
    ),
    (key("Remind me tomorrow"), "", IconName::Clock, true, || {
        Box::new(keys::Snooze {
            choice: Choice::Tomorrow,
        })
    }),
    (key("Remind me Saturday"), "", IconName::Clock, true, || {
        Box::new(keys::Snooze {
            choice: Choice::Saturday,
        })
    }),
    (key("Remind me Monday"), "", IconName::Clock, true, || {
        Box::new(keys::Snooze {
            choice: Choice::Monday,
        })
    }),
];

impl CommandSearch {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|cx| CommandState::new(window, cx));
        state.update(cx, |state, cx| state.focus(window, cx));
        let mut search = Self {
            _model: cx.observe(&model, |this, _, cx| {
                this.search(cx);
                cx.notify();
            }),
            model,
            state,
            query: String::new(),
            groups: Vec::new(),
        };
        search.search(cx);
        search
    }

    fn type_query(&mut self, query: &str, cx: &mut Context<Self>) {
        self.query = query.to_owned();
        if !query.trim().is_empty() {
            let words = query.trim().to_owned();
            self.model.read(cx).send(Command::Find(words));
        }
        self.search(cx);
        cx.notify();
    }

    /// Fills the groups. Runs again when the engine has found mail.
    fn search(&mut self, cx: &Context<Self>) {
        let model = self.model.read(cx);
        let words = self.query.trim();
        let mut groups = Vec::new();
        if !words.is_empty() {
            let rows = model.found.iter();
            let rows: Vec<_> = rows
                .filter(|(query, _)| query == words)
                .flat_map(|(_, rows)| rows)
                .collect();
            let mut mail: Vec<_> = rows.iter().take(5).map(|row| message(row)).collect();
            mail.push(Found {
                icon: IconName::Search,
                text: tf("Search mail for \"{words}\"", &[("words", words)]).into(),
                more: SharedString::default(),
                target: Target::Show(View::Search(words.to_owned())),
            });
            groups.push((t("Mail"), mail));
            let mut people: Vec<(&str, &str)> = Vec::new();
            for row in &rows {
                if !people.iter().any(|(_, address)| *address == row.address) {
                    people.push((&row.from, &row.address));
                }
            }
            let people = best(words, people, 3, |(name, address)| {
                vec![(*name).to_owned(), (*address).to_owned()]
            });
            groups.push((t("People"), people.into_iter().map(person).collect()));
            groups.push((t("Folders"), best(words, folders(model), 4, texts)));
            let places = model.destinations().into_iter().map(move_to);
            groups.push((t("Move"), best(words, places, 4, texts)));
        }
        let links = model.opened.iter();
        let links = links.flat_map(|opened| links::links(&opened.message.body));
        groups.push((t("Links"), best(words, links.map(link), 5, texts_of_link)));
        let open = model.open.is_some();
        let actions = ACTIONS
            .iter()
            .filter(|(.., needs_open, _)| open || !needs_open);
        // In a spam folder the same key brings mail back.
        let spam = model.in_spam();
        let actions = actions.map(|(name, shortcut, icon, _, action)| Found {
            icon: *icon,
            text: match spam && *name == "Move to spam" {
                true => t("Not spam").into(),
                false => t(name).into(),
            },
            more: keys::named(shortcut).into(),
            target: Target::Action(*action),
        });
        groups.push((t("Actions"), best(words, actions, ACTIONS.len(), texts)));
        groups.retain(|(_, found)| !found.is_empty());
        self.groups = groups;
    }
}

fn texts(found: &Found) -> Vec<String> {
    vec![found.text.to_string()]
}

fn link((text, link): (String, Link)) -> Found {
    let text = one_line(&text);
    Found {
        icon: IconName::External,
        text: match text.trim().is_empty() {
            true => t("Link").into(),
            false => text.into(),
        },
        // The real one, whatever the text claims.
        more: short_host(&link.host).into(),
        target: Target::Link(link),
    }
}

/// "link" finds all of them.
fn texts_of_link(found: &Found) -> Vec<String> {
    vec![
        found.text.to_string(),
        found.more.to_string(),
        t("Link").to_owned(),
    ]
}

fn message(row: &Row) -> Found {
    let subject = one_line(&row.subject);
    Found {
        icon: IconName::Mail,
        text: match subject.is_empty() {
            true => t("No subject").into(),
            false => subject.into(),
        },
        more: one_line(&row.from).into(),
        target: Target::Open(row.id),
    }
}

fn person((name, address): (&str, &str)) -> Found {
    Found {
        icon: IconName::User,
        text: one_line(name).into(),
        more: one_line(address).into(),
        target: Target::Show(View::Search(address.to_owned())),
    }
}

fn move_to((id, name): (FolderId, String)) -> Found {
    Found {
        icon: IconName::Folder,
        text: tf("Move to {name}", &[("name", &name)]).into(),
        more: SharedString::default(),
        target: Target::MoveTo(id),
    }
}

fn folders(model: &Model) -> Vec<Found> {
    let place = |icon, text: String, more: &str, view| Found {
        icon,
        text: text.into(),
        more: more.to_owned().into(),
        target: Target::Show(view),
    };
    let mut all = vec![
        place(
            IconName::Tray,
            t("All inboxes").into(),
            "",
            View::AllInboxes,
        ),
        place(IconName::Flag, t("Pinned").into(), "", View::Flagged),
        place(IconName::Drafts, t("Drafts").into(), "", View::AllDrafts),
        place(IconName::Sent, t("Sent").into(), "", View::AllSent),
        place(
            IconName::Archive,
            t("Archive").into(),
            "",
            View::AllArchived,
        ),
        place(IconName::Trash, t("Trash").into(), "", View::AllTrash),
        place(
            IconName::Paperclip,
            t("Attachments").into(),
            "",
            View::Attachments,
        ),
        place(IconName::Clock, t("Reminders").into(), "", View::Snoozed),
    ];
    for account in &model.accounts {
        for folder in model.folders.get(&account.id).into_iter().flatten() {
            all.push(place(
                folder_icon(folder.role),
                one_line(&folder.name),
                &one_line(&account.name),
                View::Folder(folder.id),
            ));
        }
    }
    all
}

impl Render for CommandSearch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let groups = self.groups.iter().map(|(name, found)| {
            let items = found.iter().map(|found| {
                let shown = found.clone();
                CommandItem::new()
                    .label(found.text.clone())
                    .child(move |_, _| {
                        h_flex()
                            .w_full()
                            .h(look.size(20.0))
                            .gap_3()
                            .child(
                                Icon::new(shown.icon)
                                    .size(look.size(16.0))
                                    .flex_none()
                                    .text_color(look.ink_secondary),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(shown.text.clone()),
                            )
                            .child(
                                div()
                                    // A host is short already, and cutting
                                    // its end would hide whose it is.
                                    .map(|more| match shown.target {
                                        Target::Link(_) => more.flex_none(),
                                        _ => more.max_w(look.size(180.0)).truncate(),
                                    })
                                    .text_color(look.ink_secondary)
                                    .child(shown.more.clone()),
                            )
                    })
            });
            CommandGroup::new().label(*name).items(items)
        });
        let on_query = cx.entity().downgrade();
        let on_confirm = on_query.clone();
        let mut palette = Palette::new(&self.state)
            .filterable(false)
            .bordered(false)
            .placeholder(t("Search mail, people, folders and actions"))
            .max_h(look.size(420.0))
            .on_query(move |query, _, cx| {
                // Fails only when the search is closed.
                let _ = on_query.update(cx, |this, cx| this.type_query(query, cx));
            })
            .on_confirm(move |place, _, cx| {
                // Fails only when the search is closed.
                let _ = on_confirm.update(cx, |this, cx| {
                    let group = this.groups.get(place.section);
                    if let Some(found) = group.and_then(|(_, found)| found.get(place.row)) {
                        cx.emit(Chosen(found.target.clone()));
                    }
                });
            });
        for group in groups {
            palette = palette.group(group);
        }
        // The palette is square, so the dialog's corners are cut here.
        div()
            .w_full()
            .rounded(px(16.0))
            .overflow_hidden()
            .text_size(look.text())
            .child(palette.rounded(px(16.0)))
    }
}
