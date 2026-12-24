use std::time::{SystemTime, UNIX_EPOCH};

use mail_builder::MessageBuilder;
use mail_builder::headers::address::{Address as Written, EmailAddress};
use thiserror::Error;
use url::Host;

use crate::text::one_line;
use crate::{Address, Draft, safe_file_name};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BuildError {
    #[error("\u{201c}{0}\u{201d} is not a complete email address.")]
    BadAddress(String),
    #[error("This message could not be written.")]
    Failed,
}

/// Writes a mail as it goes to the server. The addresses in `bcc` are not in it,
/// because everyone would see them.
pub fn build(draft: &Draft) -> Result<Vec<u8>, BuildError> {
    let from = address(&draft.from)?;
    let (_, host) = from.email.split_once('@').unwrap_or_default();
    let id = format!("{}@{host}", random_name()?);
    let mut mail = MessageBuilder::new().from(Written::Address(from));
    if !draft.to.is_empty() {
        mail = mail.to(addresses(&draft.to)?);
    }
    if !draft.cc.is_empty() {
        mail = mail.cc(addresses(&draft.cc)?);
    }
    mail = mail
        .subject(one_line(&draft.subject))
        // In UTC, because a time zone tells where the sender is.
        .date(now())
        .message_id(id);
    if let Some(id) = draft.in_reply_to.as_deref().filter(|id| is_message_id(id)) {
        mail = mail.in_reply_to(id);
    }
    let references = draft.references.iter().filter(|id| is_message_id(id));
    let references: Vec<_> = references.map(String::as_str).collect();
    if !references.is_empty() {
        mail = mail.references(references);
    }
    mail = mail.text_body(lines(&draft.text));
    if let Some(html) = &draft.html {
        mail = mail.html_body(lines(html));
    }
    for file in &draft.files {
        let name = safe_file_name(&file.name);
        mail = mail.attachment(kind(&file.mime), name, file.bytes.as_slice());
    }
    mail.write_to_vec().map_err(|_| BuildError::Failed)
}

/// An address as mail servers know it, or an error if it is not complete.
pub fn mailbox(one: &Address) -> Result<String, BuildError> {
    Ok(address(one)?.email.into_owned())
}

fn addresses(list: &[Address]) -> Result<Written<'_>, BuildError> {
    let list = list.iter().map(|one| address(one).map(Written::Address));
    Ok(Written::List(list.collect::<Result<_, _>>()?))
}

fn address(one: &Address) -> Result<EmailAddress<'_>, BuildError> {
    let bad = || BuildError::BadAddress(one.email.clone());
    let (user, host) = one.email.split_once('@').ok_or_else(bad)?;
    let fits = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-/=?^_`{|}~.".contains(c);
    if user.is_empty() || !user.chars().all(fits) {
        return Err(bad());
    }
    // Turns `bücher.example` into the form that every server knows.
    let Ok(Host::Domain(host)) = Host::parse(host) else {
        return Err(bad());
    };
    let name = one.name.as_deref().map(one_line);
    Ok(EmailAddress {
        name: name.filter(|name| !name.is_empty()).map(Into::into),
        email: format!("{user}@{host}").into(),
    })
}

/// These come from the mail that is answered. A broken one is left out.
fn is_message_id(id: &str) -> bool {
    let fits = |c: char| c.is_ascii_graphic() && !matches!(c, '<' | '>');
    !id.is_empty() && id.len() <= 900 && id.chars().all(fits)
}

/// Without this a name for the whole mail, or a line break, could end up in the
/// headers of a part.
fn kind(mime: &str) -> &str {
    let fits = |c: char| c.is_ascii_alphanumeric() || "/.+-_".contains(c);
    let whole = mime.split('/').filter(|part| !part.is_empty()).count() == 2;
    let container = mime.starts_with("multipart/") || mime.starts_with("message/");
    if whole && !container && mime.matches('/').count() == 1 && mime.chars().all(fits) {
        mime
    } else {
        "application/octet-stream"
    }
}

/// Mail knows only CR and LF together.
fn lines(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.replace('\n', "\r\n")
}

fn now() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs().cast_signed())
}

/// Random, so that it tells nothing about the computer or the time.
fn random_name() -> Result<String, BuildError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| BuildError::Failed)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
