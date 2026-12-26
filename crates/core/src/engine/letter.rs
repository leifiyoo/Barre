//! Makes a mail of what the user wrote, and stores it.

use barre_mime::{Draft, DraftFile, Message, ParseOptions, build_with_logo};

use crate::protocol::{Account, AccountId, MessageId};
use crate::store::People;
use crate::sync::changes::now;
use crate::sync::{SyncError, Vault};

/// An attachment of a stored message.
pub(super) type PartKey = (MessageId, u32);

/// A finished mail and where it belongs.
pub(super) struct Finished {
    account: AccountId,
    raw: Vec<u8>,
    message: Message,
    people: People,
}

pub(super) fn people_of(draft: &Draft) -> People {
    People {
        to: draft.to.clone(),
        cc: draft.cc.clone(),
        bcc: draft.bcc.clone(),
    }
}

/// The file of a stored message, with the name that the user gave it.
pub(super) fn named(key: PartKey, mut file: DraftFile, renamed: &[(PartKey, String)]) -> DraftFile {
    if let Some((_, name)) = renamed.iter().find(|(one, _)| *one == key) {
        file.name.clone_from(name);
    }
    file
}

/// The attachments of stored messages. The error is a sentence.
pub(super) fn take_along(
    views: &Vault,
    parts: &[PartKey],
    known: &[(PartKey, DraftFile)],
) -> Result<Result<Vec<(PartKey, DraftFile)>, String>, SyncError> {
    const NOT_HERE: &str =
        "An attachment is not on this computer. Open the message it comes from and try again.";
    let mut files = Vec::new();
    let mut open: Option<(MessageId, Vec<u8>, Message)> = None;
    for key @ (id, part) in parts {
        if let Some(file) = known.iter().find(|(known, _)| known == key) {
            files.push(file.clone());
            continue;
        }
        if open.as_ref().is_none_or(|(open, ..)| open != id) {
            let Some(raw) = views.raw(*id)? else {
                return Ok(Err(NOT_HERE.into()));
            };
            match views.reader.parse(raw.clone(), ParseOptions::default()) {
                Ok(message) => open = Some((*id, raw, message)),
                Err(error) => return Ok(Err(error.to_string())),
            }
        }
        let found = open.as_ref().and_then(|(_, raw, message)| {
            let mut all = message.attachments.iter();
            Some((raw, all.find(|one| one.part == *part)?))
        });
        let Some((raw, attachment)) = found else {
            return Ok(Err(NOT_HERE.into()));
        };
        match views.reader.attachment(raw.clone(), *part) {
            Ok(bytes) => files.push((
                *key,
                DraftFile {
                    name: attachment.name.clone(),
                    mime: attachment.mime.clone(),
                    bytes,
                },
            )),
            Err(error) => return Ok(Err(error.to_string())),
        }
    }
    Ok(Ok(files))
}

pub(super) fn finish(
    views: &Vault,
    account: &Account,
    draft: &Draft,
    logo: Option<&DraftFile>,
    people: People,
) -> Result<Result<Finished, String>, SyncError> {
    let raw = match build_with_logo(draft, logo) {
        Ok(raw) => raw,
        Err(error) => return Ok(Err(error.to_string())),
    };
    Ok(
        match views.reader.parse(raw.clone(), ParseOptions::default()) {
            Ok(message) => Ok(Finished {
                account: account.id,
                raw,
                message,
                people,
            }),
            Err(error) => Err(error.to_string()),
        },
    )
}

/// The file comes first, so there is no mail without its text.
pub(super) fn store(views: &Vault, mail: Finished) -> Result<MessageId, SyncError> {
    let headers = &mail.message.headers;
    let added =
        views
            .store()
            .add_written(mail.account, headers, mail.raw.len(), &mail.people, now());
    let id = added?;
    views.files.write(id, &mail.raw)?;
    views.store().set_body(id, &mail.message)?;
    Ok(id)
}
