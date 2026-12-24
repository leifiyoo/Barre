use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;

use barre_mime::{Headers, ParseOptions};
use barre_net::{MailSession, RemoteHeader};
use sha2::{Digest, Sha256};

use super::{Mailbox, SyncError, Vault};
use crate::protocol::Role;
use crate::sandbox::{Reader, WorkerError};
use crate::store::{FolderPlace, MessageKey, NewMessage};

impl<S: MailSession> Mailbox<S> {
    /// Reads headers in the worker and stores them. A message that is known from
    /// another folder only gets a second place.
    pub(super) async fn store_headers(
        &mut self,
        place: &FolderPlace,
        headers: Vec<RemoteHeader>,
        changed: &mut bool,
    ) -> Result<(), SyncError> {
        if headers.is_empty() {
            return Ok(());
        }
        let folder = place.clone();
        let new = self
            .vault
            .run(move |vault| store_headers(vault, &folder, headers))
            .await?;
        *changed = true;
        if place.role == Some(Role::Inbox) {
            self.found.new.extend(new);
        }
        Ok(())
    }
}

fn store_headers(
    vault: &Vault,
    folder: &FolderPlace,
    headers: Vec<RemoteHeader>,
) -> Result<Vec<crate::protocol::MessageId>, SyncError> {
    let keys: Vec<_> = headers
        .iter()
        .map(|header| (header.uid, header.flags, key_of(folder, header)))
        .collect();
    let unknown = vault.store().place_known(folder.id, &keys)?;
    let mut new: Vec<_> = headers
        .into_iter()
        .zip(keys)
        .filter(|(header, _)| unknown.contains(&header.uid))
        .collect();
    let contents: Vec<_> = new.iter().map(|(header, _)| content_of(header)).collect();
    let raw = new
        .iter_mut()
        .map(|(header, _)| std::mem::take(&mut header.raw));
    let read = read_all(vault.reader.as_ref(), raw.collect())?;
    let new: Vec<_> = new
        .into_iter()
        .zip(read)
        .zip(contents)
        .map(|(((header, (.., key)), headers), content)| NewMessage {
            uid: header.uid,
            flags: header.flags,
            key,
            content: Some(content),
            headers,
            received: header.received,
            size: header.size,
            gmail_thread: header.gmail_thread,
        })
        .collect();
    Ok(vault.store().upsert_headers(folder.id, &new)?)
}

/// Each header gets a process of its own, so several run at the same time. Half
/// of the processor stays free for the user.
fn read_all(reader: &dyn Reader, raw: Vec<Vec<u8>>) -> Result<Vec<Headers>, SyncError> {
    let cores = thread::available_parallelism().map_or(2, usize::from);
    let workers = (cores / 2).clamp(1, 8).min(raw.len());
    let next = AtomicUsize::new(0);
    let results = Mutex::new(vec![Headers::default(); raw.len()]);
    let work = || {
        while let Some((at, raw)) = {
            let at = next.fetch_add(1, Ordering::Relaxed);
            raw.get(at).map(|raw| (at, raw))
        } {
            let read = || reader.parse(raw.clone(), ParseOptions::default());
            let read = match read() {
                // A good mail can fail once, such as when the computer sleeps.
                Err(WorkerError::TooSlow | WorkerError::Crashed) => read(),
                done => done,
            };
            let headers = match read {
                Ok(message) => message.headers,
                Err(WorkerError::Start(_)) => return Err(SyncError::Worker),
                // Shown without sender and subject until the whole message is
                // here. Leaving it out would hide that there is a mail.
                Err(_) => Headers::default(),
            };
            let mut results = results.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(place) = results.get_mut(at) {
                *place = headers;
            }
        }
        Ok(())
    };
    thread::scope(|scope| {
        let all: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        all.into_iter()
            .try_for_each(|one| one.join().unwrap_or(Err(SyncError::Stopped)))
    })?;
    Ok(results.into_inner().unwrap_or_else(PoisonError::into_inner))
}

/// The same when the mail moved, even if the server changed its time of arrival.
fn content_of(header: &RemoteHeader) -> MessageKey {
    let hash = Sha256::new().chain_update(&header.raw);
    hash.chain_update(header.size.to_le_bytes())
        .finalize()
        .into()
}

/// The same for the same mail in every folder. Gmail has a number for that,
/// elsewhere the headers with their `Message-ID`, the size and the time of
/// arrival do. A sender can repeat the first two, but not the last.
fn key_of(folder: &FolderPlace, header: &RemoteHeader) -> MessageKey {
    let mut hash = Sha256::new();
    if let Some(id) = header.gmail_id {
        hash.update(b"gmail");
        hash.update(id.to_le_bytes());
        return hash.finalize().into();
    }
    hash.update(content_of(header));
    hash.update(header.received.to_le_bytes());
    let mut lines = header.raw.split(|byte| *byte == b'\n');
    let named = lines.any(|line| {
        let name = line.get(..11);
        name.is_some_and(|name| name.eq_ignore_ascii_case(b"message-id:"))
    });
    // Two unfinished drafts can be the same in every other line. And without a
    // time of arrival, a sender could make two mails the same.
    if !named || header.received == 0 {
        hash.update(folder.id.0.to_le_bytes());
        hash.update(header.uid.to_le_bytes());
    }
    hash.finalize().into()
}
