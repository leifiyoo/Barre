use std::time::{SystemTime, UNIX_EPOCH};

use mail_builder::MessageBuilder;
use mail_builder::headers::address::{Address as Written, EmailAddress};
use mail_builder::headers::date::Date;
use mail_builder::mime::MimePart;
use thiserror::Error;
use url::Host;

use crate::rsvp::REPLY_KIND;
use crate::signature::LOGO_ID;
use crate::text::one_line;
use crate::{Address, Draft, DraftFile, safe_file_name};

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
    build_with_logo(draft, None)
}

/// [`build`] with the picture that the HTML of a signature shows.
pub fn build_with_logo(draft: &Draft, logo: Option<&DraftFile>) -> Result<Vec<u8>, BuildError> {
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
    let logo_id = format!("cid:{LOGO_ID}");
    let logo = logo.filter(|_| draft.html.as_ref().is_some_and(|h| h.contains(&logo_id)));
    match (&draft.html, logo) {
        (Some(html), Some(logo)) => mail = mail.body(with_picture(draft, html, logo)),
        (html, _) => {
            mail = mail.text_body(lines(&draft.text));
            if let Some(html) = html {
                mail = mail.html_body(lines(html));
            }
            for file in &draft.files {
                let name = safe_file_name(&file.name);
                mail = mail.attachment(kind(&file.mime), name, file.bytes.as_slice());
            }
        }
    }
    mail.write_to_vec().map_err(|_| BuildError::Failed)
}

/// The text and the HTML, with the picture as a part of the HTML.
fn with_picture<'a>(draft: &'a Draft, html: &str, logo: &'a DraftFile) -> MimePart<'a> {
    let picture = MimePart::new(kind(&logo.mime), logo.bytes.as_slice())
        .inline()
        .cid(LOGO_ID);
    let shown = vec![MimePart::new("text/html", lines(html)), picture];
    let body = MimePart::new(
        "multipart/alternative",
        vec![
            MimePart::new("text/plain", lines(&draft.text)),
            MimePart::new("multipart/related", shown),
        ],
    );
    if draft.files.is_empty() {
        return body;
    }
    let files = draft.files.iter().map(|file| {
        MimePart::new(kind(&file.mime), file.bytes.as_slice())
            .attachment(safe_file_name(&file.name))
    });
    MimePart::new(
        "multipart/mixed",
        std::iter::once(body).chain(files).collect::<Vec<_>>(),
    )
}

/// Gives a built mail the date `unix`. A mail that waited for its time would
/// otherwise arrive as old as the day it was written.
pub fn redate(raw: &[u8], unix: i64) -> Vec<u8> {
    let date = format!("Date: {}", Date::new(unix).to_rfc822());
    let mut out = Vec::with_capacity(raw.len() + date.len());
    let mut lines = raw.split_inclusive(|byte| *byte == b'\n');
    for line in &mut lines {
        if line == b"\r\n" {
            out.extend_from_slice(line);
            break;
        }
        match line.starts_with(b"Date:") {
            true => {
                out.extend_from_slice(date.as_bytes());
                out.extend_from_slice(b"\r\n");
            }
            false => out.extend_from_slice(line),
        }
    }
    // The text stays as it is, also a line in it that looks like a header.
    lines.for_each(|line| out.extend_from_slice(line));
    out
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
    // Barre supports unquoted local parts. Each dot separates two atoms.
    if user.len() > 64 || user.split('.').any(str::is_empty) || !user.chars().all(fits) {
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
    if mime == REPLY_KIND {
        return mime;
    }
    let fits = |c: char| c.is_ascii_alphanumeric() || "/.+-_".contains(c);
    let whole = mime.split('/').filter(|part| !part.is_empty()).count() == 2;
    let top = mime.split_once('/').map_or("", |(top, _)| top);
    let container = top.eq_ignore_ascii_case("multipart") || top.eq_ignore_ascii_case("message");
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
