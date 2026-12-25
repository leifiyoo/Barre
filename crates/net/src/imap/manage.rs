//! Creates, renames and deletes folders.

use async_imap::imap_proto::{MailboxDatum, Response};

use super::ImapSession;
use super::command::{Limit, quoted};
use super::utf7;
use crate::NetError;

/// How the server builds the path of a folder.
#[derive(Debug, Default)]
struct Tree {
    /// Between a folder and the one in it.
    delimiter: Option<String>,
    /// Some servers want every folder below the inbox.
    prefix: String,
}

async fn tree(session: &mut ImapSession) -> Result<Tree, NetError> {
    let mut delimiter = None;
    let mut paths = Vec::new();
    session
        .run("LIST \"\" \"*\"", Limit::SMALL, &mut |answer| {
            if let Response::MailboxData(MailboxDatum::List(list)) = answer {
                if list.name.eq_ignore_ascii_case("INBOX") {
                    delimiter = list.delimiter.as_deref().map(ToOwned::to_owned);
                } else {
                    paths.push(list.name.to_string());
                }
            }
        })
        .await?;
    let prefix = prefix(delimiter.as_deref(), &paths);
    Ok(Tree { delimiter, prefix })
}

fn prefix(delimiter: Option<&str>, others: &[String]) -> String {
    let Some(delimiter) = delimiter else {
        return String::new();
    };
    let prefix = format!("INBOX{delimiter}");
    let below = |path: &String| path.starts_with(&prefix);
    match !others.is_empty() && others.iter().all(below) {
        true => prefix,
        false => String::new(),
    }
}

/// A name in the path. It must not start a folder in a folder by accident.
fn part(name: &str, delimiter: Option<&str>) -> Result<String, NetError> {
    if let Some(delimiter) = delimiter.filter(|delimiter| !delimiter.is_empty())
        && name.contains(delimiter)
    {
        let reason = format!("A folder name cannot contain \"{delimiter}\".");
        return Err(NetError::Refused(reason));
    }
    Ok(utf7::encode(name))
}

pub(super) async fn create(session: &mut ImapSession, name: &str) -> Result<(), NetError> {
    let tree = tree(session).await?;
    let path = format!("{}{}", tree.prefix, part(name, tree.delimiter.as_deref())?);
    let path = quoted(&path)?;
    let command = format!("CREATE {path}");
    session.run(&command, Limit::SMALL, &mut |_| {}).await?;
    subscribe(session, "SUBSCRIBE", &path).await
}

/// The new name takes the place of the last part. Returns the new path.
pub(super) async fn rename(
    session: &mut ImapSession,
    path: &str,
    name: &str,
) -> Result<String, NetError> {
    let tree = tree(session).await?;
    let delimiter = tree.delimiter.as_deref().filter(|one| !one.is_empty());
    let name = part(name, delimiter)?;
    let new = match delimiter.and_then(|one| path.rsplit_once(one).map(|split| (split.0, one))) {
        Some((parent, delimiter)) => format!("{parent}{delimiter}{name}"),
        None => name,
    };
    let (from, to) = (quoted(path)?, quoted(&new)?);
    let command = format!("RENAME {from} {to}");
    session.run(&command, Limit::SMALL, &mut |_| {}).await?;
    subscribe(session, "UNSUBSCRIBE", &from).await?;
    subscribe(session, "SUBSCRIBE", &to).await?;
    Ok(new)
}

pub(super) async fn delete(session: &mut ImapSession, path: &str) -> Result<(), NetError> {
    let path = quoted(path)?;
    let command = format!("DELETE {path}");
    session.run(&command, Limit::SMALL, &mut |_| {}).await?;
    subscribe(session, "UNSUBSCRIBE", &path).await
}

/// Other mail programs may show only what is subscribed. A server that refuses
/// this has done the change all the same.
async fn subscribe(session: &mut ImapSession, what: &str, path: &str) -> Result<(), NetError> {
    let command = format!("{what} {path}");
    match session.run(&command, Limit::SMALL, &mut |_| {}).await {
        Err(NetError::Refused(_)) => Ok(()),
        done => done,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inbox_holds_all_folders_only_if_all_are_in_it() {
        let paths = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
        let below = paths(&["INBOX.Sent", "INBOX.Trash"]);
        assert_eq!(prefix(Some("."), &below), "INBOX.");
        assert_eq!(prefix(Some("."), &paths(&["INBOX.Sent", "Trash"])), "");
        assert_eq!(prefix(Some("/"), &paths(&[])), "");
        assert_eq!(prefix(None, &below), "");
    }

    #[test]
    fn a_name_does_not_nest_by_accident() {
        assert!(part("a/b", Some("/")).is_err());
        assert_eq!(part("a.b", Some("/")).unwrap(), "a.b");
    }
}
