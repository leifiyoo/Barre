//! A mailbox in memory instead of a server.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use super::gmail;
use barre_net::{
    BodyPart, Flags, FolderState, IdleEvent, MailSession, NetError, RemoteFolder, RemoteHeader,
    Role, SearchFor, UidRange,
};

#[derive(Clone)]
pub struct Mail {
    pub flags: Flags,
    pub raw: Vec<u8>,
    pub received: i64,
    pub changed: u64,
    /// Gmail shows one mail in several folders, with the same number.
    pub gmail: Option<u64>,
}

#[derive(Default)]
pub struct Folder {
    pub role: Option<Role>,
    pub validity: u32,
    pub next: u32,
    pub mails: BTreeMap<u32, Mail>,
}

#[derive(Default)]
pub struct Server {
    pub folders: BTreeMap<String, Folder>,
    pub condstore: bool,
    pub modseq: u64,
    /// What it was asked for.
    pub log: Vec<String>,
    /// The connection drops when it is asked for this.
    pub drop_on: Option<String>,
    pub refuse: Option<String>,
    pub full_on: Option<String>,
    /// It says that it tells about new mail, and then does not.
    pub mute: bool,
    /// The connection drops after the server did this.
    pub drop_after: Option<String>,
}

#[derive(Clone, Default)]
pub struct Fake {
    pub server: Arc<Mutex<Server>>,
    open: String,
    /// Kept as long as this connection is.
    _guard: Option<Arc<dyn Send + Sync>>,
}

pub fn raw(n: u32) -> Vec<u8> {
    format!(
        "Message-ID: <{n}@example.com>\r\nFrom: Mia <mia@example.com>\r\n\
         Subject: mail {n}\r\n\r\nText of {n}"
    )
    .into_bytes()
}

impl Fake {
    pub fn new() -> Self {
        let fake = Self::default();
        for (path, role) in [
            ("INBOX", Some(Role::Inbox)),
            ("Archive", Some(Role::Archive)),
            ("Drafts", Some(Role::Drafts)),
            ("Sent", Some(Role::Sent)),
            ("Trash", Some(Role::Trash)),
            ("Spam", Some(Role::Spam)),
        ] {
            let folder = Folder {
                role,
                validity: 1,
                next: 1,
                ..Folder::default()
            };
            fake.lock().folders.insert(path.into(), folder);
        }
        fake
    }

    /// Another connection to the same mailbox.
    pub fn counted(&self, guard: Arc<dyn Send + Sync>) -> Self {
        Self {
            server: self.server.clone(),
            open: String::new(),
            _guard: Some(guard),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Server> {
        self.server.lock().unwrap()
    }

    pub fn deliver(&self, path: &str, raw: Vec<u8>) -> u32 {
        let mut server = self.lock();
        server.modseq += 1;
        let changed = server.modseq;
        let folder = server.folders.get_mut(path).unwrap();
        let uid = folder.next;
        folder.next += 1;
        let mail = Mail {
            flags: Flags::default(),
            raw,
            received: super::NOW + i64::from(uid),
            changed,
            gmail: None,
        };
        folder.mails.insert(uid, mail);
        uid
    }

    /// Delivered at a time of the real clock.
    pub fn arrived(&self, path: &str, uid: u32, received: i64) {
        let mut server = self.lock();
        let folder = server.folders.get_mut(path).unwrap();
        folder.mails.get_mut(&uid).unwrap().received = received;
    }

    pub fn flag(&self, path: &str, uid: u32, flags: Flags) {
        let mut server = self.lock();
        server.modseq += 1;
        let changed = server.modseq;
        let mail = server.folders.get_mut(path).unwrap();
        let mail = mail.mails.get_mut(&uid).unwrap();
        (mail.flags, mail.changed) = (flags, changed);
    }

    /// How often it was asked for something that starts like this.
    pub fn asked(&self, start: &str) -> usize {
        let server = self.lock();
        let asked = server.log.iter().filter(|line| line.starts_with(start));
        asked.count()
    }

    fn next_modseq(&self) -> u64 {
        let mut server = self.lock();
        server.modseq += 1;
        server.modseq
    }

    fn ask<T>(
        &self,
        what: String,
        answer: impl FnOnce(&mut Folder, bool) -> T,
    ) -> Result<T, NetError> {
        let mut server = self.lock();
        if server
            .drop_on
            .as_ref()
            .is_some_and(|on| what.starts_with(on))
        {
            return Err(NetError::Unreachable);
        }
        if server
            .refuse
            .as_ref()
            .is_some_and(|on| what.starts_with(on))
        {
            return Err(NetError::Refused("not today".into()));
        }
        if server
            .full_on
            .as_ref()
            .is_some_and(|on| what.starts_with(on))
        {
            return Err(NetError::MailboxFull("5 GB of 5 GB used".into()));
        }
        server.log.push(what);
        let condstore = server.condstore;
        let folder = server.folders.get_mut(&self.open);
        Ok(answer(folder.ok_or(NetError::Protocol)?, condstore))
    }
}

fn describe(uids: &UidRange) -> String {
    match uids {
        UidRange::From(first) => format!("{first}:*"),
        UidRange::List(list) => {
            let edge = |uid: Option<&u32>| uid.copied().unwrap_or(0);
            format!("{}..{}", edge(list.iter().min()), edge(list.iter().max()))
        }
    }
}

fn wanted(uids: &UidRange, uid: u32) -> bool {
    match uids {
        UidRange::From(first) => uid >= *first,
        UidRange::List(list) => list.contains(&uid),
    }
}

impl MailSession for Fake {
    async fn folders(&mut self) -> Result<Vec<RemoteFolder>, NetError> {
        let server = self.lock();
        let all = server.folders.iter().map(|(path, folder)| RemoteFolder {
            path: path.clone(),
            name: path.clone(),
            role: folder.role,
        });
        Ok(all.collect())
    }

    async fn create_folder(&mut self, name: &str) -> Result<(), NetError> {
        let mut server = self.lock();
        if server.folders.contains_key(name) {
            return Err(NetError::Refused("The folder exists.".into()));
        }
        let folder = Folder {
            validity: 1,
            next: 1,
            ..Folder::default()
        };
        server.folders.insert(name.into(), folder);
        Ok(())
    }

    async fn rename_folder(&mut self, path: &str, name: &str) -> Result<String, NetError> {
        let mut server = self.lock();
        let folder = server.folders.remove(path).ok_or(NetError::Gone)?;
        server.folders.insert(name.into(), folder);
        Ok(name.into())
    }

    async fn delete_folder(&mut self, path: &str) -> Result<(), NetError> {
        let folder = self.lock().folders.remove(path);
        folder.map(|_| ()).ok_or(NetError::Gone)
    }

    async fn select(&mut self, path: &str) -> Result<FolderState, NetError> {
        path.clone_into(&mut self.open);
        let modseq = self.lock().modseq;
        self.ask(format!("select {path}"), |folder, condstore| FolderState {
            uid_validity: folder.validity,
            uid_next: folder.next,
            highest_modseq: condstore.then_some(modseq),
            exists: folder.mails.len() as u32,
        })
    }

    async fn uids(&mut self) -> Result<Vec<u32>, NetError> {
        self.ask("uids".into(), |folder, _| {
            folder.mails.keys().copied().collect()
        })
    }

    async fn headers(&mut self, uids: UidRange) -> Result<Vec<RemoteHeader>, NetError> {
        self.ask(format!("headers {}", describe(&uids)), |folder, _| {
            let all = folder.mails.iter().filter(|(uid, _)| wanted(&uids, **uid));
            all.map(|(uid, mail)| RemoteHeader {
                uid: *uid,
                flags: mail.flags,
                size: mail.raw.len() as u32,
                received: mail.received,
                raw: mail.raw.clone(),
                gmail_id: mail.gmail,
                gmail_thread: mail.gmail,
            })
            .collect()
        })
    }

    async fn flags(
        &mut self,
        uids: UidRange,
        since: Option<u64>,
    ) -> Result<Vec<(u32, Flags)>, NetError> {
        let what = format!("flags {} since {since:?}", describe(&uids));
        self.ask(what, |folder, _| {
            let all = folder.mails.iter().filter(|(uid, mail)| {
                wanted(&uids, **uid) && since.is_none_or(|since| mail.changed > since)
            });
            all.map(|(uid, mail)| (*uid, mail.flags)).collect()
        })
    }

    async fn body_part(&mut self, uid: u32, start: u32, length: u32) -> Result<BodyPart, NetError> {
        let what = match start {
            0 => format!("body {} {uid}", self.open),
            _ => format!("more {} {uid} from {start}", self.open),
        };
        self.ask(what, |folder, _| {
            let mail = folder.mails.get(&uid).ok_or(NetError::Gone)?;
            let rest = mail.raw.iter().skip(start as usize);
            let bytes: Vec<u8> = rest.take(length as usize).copied().collect();
            Ok(BodyPart {
                last: bytes.len() < length as usize,
                bytes,
            })
        })?
    }

    async fn set_flags(&mut self, uids: &[u32], flags: Flags, on: bool) -> Result<(), NetError> {
        let what = format!("set {} {uids:?} {on}", self.open);
        let modseq = self.next_modseq();
        self.ask(what, |folder, _| {
            for uid in uids {
                if let Some(mail) = folder.mails.get_mut(uid) {
                    let set = |old: &mut bool, new: bool| *old = if new { on } else { *old };
                    set(&mut mail.flags.seen, flags.seen);
                    set(&mut mail.flags.flagged, flags.flagged);
                    set(&mut mail.flags.answered, flags.answered);
                    mail.changed = modseq;
                }
            }
        })
    }

    async fn move_to(&mut self, uids: &[u32], path: &str) -> Result<(), NetError> {
        let what = format!("move {} {uids:?} {path}", self.open);
        let moved: Vec<Mail> = self.ask(what, |folder, _| {
            let taken = uids.iter().filter_map(|uid| folder.mails.remove(uid));
            taken.collect()
        })?;
        let mut server = self.lock();
        let moved = gmail::after_move(&mut server, moved, path);
        let target = server.folders.get_mut(path).unwrap();
        for mail in moved {
            target.mails.insert(target.next, mail);
            target.next += 1;
        }
        server.modseq += 1;
        let after = server.drop_after.take();
        match after {
            Some(on) if on == "move" => Err(NetError::Unreachable),
            other => {
                server.drop_after = other;
                Ok(())
            }
        }
    }

    async fn expunge(&mut self, uids: &[u32]) -> Result<(), NetError> {
        self.next_modseq();
        self.ask(format!("expunge {} {uids:?}", self.open), |folder, _| {
            folder.mails.retain(|uid, _| !uids.contains(uid));
        })
    }

    async fn append(&mut self, path: &str, raw: &[u8], flags: Flags) -> Result<(), NetError> {
        let open = std::mem::replace(&mut self.open, path.into());
        let asked = self.ask(format!("append {path}"), |_, _| ());
        self.open = open;
        asked?;
        let uid = self.deliver(path, raw.to_vec());
        self.flag(path, uid, flags);
        Ok(())
    }

    async fn idle(&mut self, timeout: Duration) -> Result<IdleEvent, NetError> {
        let before = self.lock().modseq;
        let end = tokio::time::Instant::now() + timeout;
        while tokio::time::Instant::now() < end {
            let (mute, now) = {
                let server = self.lock();
                (server.mute, server.modseq)
            };
            if !mute && now != before {
                return Ok(IdleEvent::Changed);
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        Ok(IdleEvent::TimedOut)
    }

    /// Knows only text, as one word.
    async fn search(&mut self, wanted: &SearchFor) -> Result<Vec<u32>, NetError> {
        let wanted = wanted.text.clone();
        self.ask(format!("search {}", self.open), |folder, _| {
            let mails = folder.mails.iter();
            let fits = mails.filter(|(_, mail)| {
                let raw = String::from_utf8_lossy(&mail.raw);
                wanted.iter().all(|word| raw.contains(word))
            });
            fits.map(|(uid, _)| *uid).collect()
        })
    }
}
