use async_imap::imap_proto::{MailboxDatum, NameAttribute, Response, ResponseCode};

use super::ImapSession;
use super::command::{Limit, quoted};
use super::utf7;
use crate::{FolderState, NetError, RemoteFolder, Role};

const MOST_FOLDERS: usize = 2_000;
const LONGEST_NAME: usize = 200;

struct Found {
    path: String,
    delimiter: Option<String>,
    role: Option<Role>,
}

pub(super) async fn list(session: &mut ImapSession) -> Result<Vec<RemoteFolder>, NetError> {
    let mut found = Vec::new();
    let mut inbox = false;
    session
        .run("LIST \"\" \"*\"", Limit::SMALL, &mut |answer| {
            inbox |= is_inbox(answer);
            if found.len() < MOST_FOLDERS {
                found.extend(read(answer));
            }
        })
        .await?;
    if !inbox {
        // Every mailbox has one. A list that was cut must not look like a
        // mailbox whose folders were deleted.
        return Err(NetError::Odd("folders: no inbox".into()));
    }
    Ok(name(found))
}

fn is_inbox(answer: &Response<'_>) -> bool {
    match answer {
        Response::MailboxData(MailboxDatum::List(list)) => list.name.eq_ignore_ascii_case("INBOX"),
        _ => false,
    }
}

fn read(answer: &Response<'_>) -> Option<Found> {
    let Response::MailboxData(MailboxDatum::List(list)) = answer else {
        return None;
    };
    let mut role = None;
    for mark in &list.name_attributes {
        match mark {
            NameAttribute::NoSelect => return None,
            NameAttribute::Extension(name) if name.eq_ignore_ascii_case("\\NonExistent") => {
                return None;
            }
            NameAttribute::All => role = Some(Role::All),
            NameAttribute::Archive => role = Some(Role::Archive),
            NameAttribute::Drafts => role = Some(Role::Drafts),
            NameAttribute::Flagged => role = Some(Role::Flagged),
            NameAttribute::Junk => role = Some(Role::Spam),
            NameAttribute::Sent => role = Some(Role::Sent),
            NameAttribute::Trash => role = Some(Role::Trash),
            _ => {}
        }
    }
    // Quoted names arrive with their escapes.
    let path = list.name.replace("\\\"", "\"").replace("\\\\", "\\");
    if path.eq_ignore_ascii_case("INBOX") {
        role = Some(Role::Inbox);
    }
    Some(Found {
        path,
        delimiter: list.delimiter.as_deref().map(ToOwned::to_owned),
        role,
    })
}

/// Fills in roles that the server did not mark, and gives each role once.
fn name(mut found: Vec<Found>) -> Vec<RemoteFolder> {
    let marked: Vec<_> = found.iter().filter_map(|folder| folder.role).collect();
    let mut given = Vec::new();
    for folder in &mut found {
        if folder.role.is_none() {
            folder.role = role_of(&folder.path).filter(|role| !marked.contains(role));
        }
        folder.role = folder.role.filter(|role| !given.contains(role));
        given.extend(folder.role);
    }
    let named = found.into_iter().map(|folder| RemoteFolder {
        name: match folder.role {
            Some(role) => title(role).to_owned(),
            None => readable(&folder.path, folder.delimiter.as_deref()),
        },
        path: folder.path,
        role: folder.role,
    });
    named.collect()
}

fn title(role: Role) -> &'static str {
    match role {
        Role::Inbox => "Inbox",
        Role::Sent => "Sent",
        Role::Drafts => "Drafts",
        Role::Archive => "Archive",
        Role::Trash => "Trash",
        Role::Spam => "Spam",
        Role::All => "All mail",
        Role::Flagged => "Flagged",
    }
}

/// iCloud and older servers do not mark their folders.
fn role_of(path: &str) -> Option<Role> {
    let name = utf7::decode(path).to_lowercase();
    let name = name.strip_prefix("inbox.").unwrap_or(&name);
    let name = name.strip_prefix("inbox/").unwrap_or(name);
    Some(match name {
        "sent" | "sent messages" | "sent items" | "sent mail" | "gesendet"
        | "gesendete objekte" | "gesendete elemente" => Role::Sent,
        "drafts" | "draft" | "entwürfe" | "entwurf" => Role::Drafts,
        "archive" | "archives" | "archiv" => Role::Archive,
        "trash"
        | "deleted"
        | "deleted messages"
        | "deleted items"
        | "papierkorb"
        | "gelöscht"
        | "gelöschte objekte"
        | "gelöschte elemente" => Role::Trash,
        "spam" | "junk" | "junk e-mail" | "junk email" | "bulk" | "bulk mail" | "spamverdacht"
        | "unerwünscht" => Role::Spam,
        _ => return None,
    })
}

fn readable(path: &str, delimiter: Option<&str>) -> String {
    let path = utf7::decode(path);
    let parts: Vec<_> = match delimiter.filter(|delimiter| !delimiter.is_empty()) {
        Some(delimiter) => path.split(delimiter).collect(),
        None => vec![path.as_str()],
    };
    // Some servers put everything below the inbox.
    let start = usize::from(
        parts.len() > 1
            && parts
                .first()
                .is_some_and(|first| first.eq_ignore_ascii_case("INBOX") || *first == "[Gmail]"),
    );
    let name = parts.get(start..).unwrap_or_default().join(" / ");
    let name = name.chars().filter(|c| !c.is_control());
    name.take(LONGEST_NAME).collect()
}

pub(super) async fn select(session: &mut ImapSession, path: &str) -> Result<FolderState, NetError> {
    let changes = match session.abilities.condstore {
        true => " (CONDSTORE)",
        false => "",
    };
    let command = format!("SELECT {}{changes}", quoted(path)?);
    let mut state = FolderState::default();
    let mut said = None;
    session.empty = false;
    session
        .run(&command, Limit::SMALL, &mut |answer| match answer {
            Response::MailboxData(MailboxDatum::Exists(count)) => said = Some(*count),
            Response::Data { outcome, .. } => match outcome.code {
                Some(ResponseCode::UidValidity(value)) => state.uid_validity = value,
                Some(ResponseCode::UidNext(value)) => state.uid_next = value,
                Some(ResponseCode::HighestModSeq(value)) => state.highest_modseq = Some(value),
                _ => {}
            },
            _ => {}
        })
        .await?;
    if state.uid_validity == 0 {
        // Without it nobody knows whether a UID still means the same message.
        return Err(NetError::Odd("open a folder: no UIDVALIDITY".into()));
    }
    session.empty = said == Some(0);
    state.exists = said.unwrap_or_default();
    Ok(state)
}
