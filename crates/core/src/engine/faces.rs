//! The pictures of companies beside their mail. Many come with Barre. The others
//! come from the company's own site and are kept, so a site is asked about once a
//! month, whatever it sends.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use barre_mime::{Bitmap, FACE, ParseOptions};
use barre_net::{StrangerError, on_page};
use tokio::sync::{Mutex, Semaphore};
use tokio::task::JoinSet;

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::faces::{is_well_known, site_of};
use crate::logos;
use crate::protocol::{AccountId, Event, SenderPictures};
use crate::store::Face;
use crate::sync::{SyncError, Vault, checks_of, now};

/// Sites that are asked at the same time.
const MOST_ASKED: usize = 8;
/// Older mail gets its sender checked when it is opened.
const LOOK_BACK: usize = 2_000;
/// So many of them are checked before the list shows the news.
const SHOW_AFTER: usize = 100;
/// Sites that are asked at once when the user wants every logo.
const MOST_AHEAD: usize = 200;

/// What runs for the pictures. Dropping it ends all of it.
pub(super) struct Faces {
    turns: Arc<Semaphore>,
    tasks: JoinSet<()>,
    /// Sites that nobody has an answer about yet, and the turn to report it.
    left: Arc<AtomicUsize>,
    report: Arc<Mutex<()>>,
}

impl Default for Faces {
    fn default() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(MOST_ASKED)),
            tasks: JoinSet::new(),
            left: Arc::default(),
            report: Arc::default(),
        }
    }
}

impl<C: Connect> Core<C> {
    /// The window shows mail from this site and asks once for each.
    pub fn show_face(&mut self, site: String) {
        // The window only knows sites that `site_of` named. This makes sure.
        let is_site = site_of(&format!("x@{site}")).as_deref() == Some(&site);
        if !is_site || self.settings.sender_pictures == SenderPictures::Never {
            return;
        }
        // Nobody is asked for these, so any sender may have one.
        if let Some(face) = logos::brand(&site) {
            // Fails only when the window is gone.
            let _ = self.events.try_send(Event::Face(site, Arc::new(face)));
            return;
        }
        if !self.may_ask(&site) {
            return;
        }
        let (connect, views) = (self.connect.clone(), self.views.clone());
        let (events, turns) = (self.events.clone(), self.faces.turns.clone());
        while self.faces.tasks.try_join_next().is_some() {}
        let (left, report) = (self.faces.left.clone(), self.faces.report.clone());
        left.fetch_add(1, Ordering::Relaxed);
        let done = events.clone();
        let fetch = async move {
            let Ok(_turn) = turns.acquire_owned().await else {
                return;
            };
            let show = |rgba: Vec<u8>| {
                let face = Bitmap {
                    width: FACE,
                    height: FACE,
                    rgba,
                };
                // Fails only when the window is gone.
                let _ = events.try_send(Event::Face(site.clone(), Arc::new(face)));
            };
            let name = site.clone();
            let known = views.run(move |views| Ok(views.store().face(&name, now())?));
            match known.await {
                Ok(Face::Picture(rgba)) => return show(rgba),
                Ok(Face::Old(rgba)) => show(rgba),
                Ok(Face::Unknown) => {}
                // Without a picture the sender has a gradient, so nothing is wrong.
                Ok(Face::None) | Err(_) => return,
            }
            let Ok(found) = look_up(&connect, &views, &site).await else {
                return;
            };
            let (name, rgba) = (site.clone(), found.map(|face| face.rgba));
            let kept = rgba.clone();
            let keep = views
                .run(move |views| Ok(views.store().set_face(&name, kept.as_deref(), now())?));
            if keep.await.is_ok()
                && let Some(rgba) = rgba
            {
                show(rgba);
            }
        };
        self.faces.tasks.spawn(async move {
            // The turn to report keeps the counts in order.
            let count = async |change: fn(&AtomicUsize) -> usize| {
                let _turn = report.lock().await;
                // Fails only when the window is gone.
                let _ = done.send(Event::LogosLoading(change(&left))).await;
            };
            count(|left| left.load(Ordering::Relaxed)).await;
            fetch.await;
            count(|left| left.fetch_sub(1, Ordering::Relaxed).saturating_sub(1)).await;
        });
    }

    /// Asks ahead for the senders in the list, so that the logos are there when
    /// the user comes back from the settings.
    pub async fn load_faces(&mut self) {
        let senders = self
            .views
            .run(|views| Ok(views.store().proven_senders(MOST_AHEAD * 5)?));
        let Ok(senders) = senders.await else {
            return;
        };
        let mut sites: Vec<String> = Vec::new();
        for site in senders.iter().filter_map(|address| site_of(address)) {
            if sites.len() < MOST_AHEAD && !sites.contains(&site) {
                sites.push(site);
            }
        }
        for site in sites {
            self.show_face(site);
        }
    }

    /// A site that a stranger made for one mail would learn the IP address of
    /// whoever has it in the list.
    fn may_ask(&self, site: &str) -> bool {
        let mut trusted = self.settings.trusted_senders.iter();
        match self.settings.sender_pictures {
            SenderPictures::All => true,
            SenderPictures::Never => false,
            SenderPictures::WellKnown => {
                is_well_known(site) || trusted.any(|one| site_of(one).as_deref() == Some(site))
            }
        }
    }

    /// The user does not want them any more: nothing asks, and nothing is kept.
    pub async fn forget_faces(&mut self) {
        self.faces = Faces::default();
        self.emit(Event::LogosLoading(0));
        self.write(|views| Ok(views.store().forget_faces()?)).await;
    }

    /// Checks the senders of mail that came before Barre did that.
    pub fn check_older_senders(&mut self, account: AccountId) {
        let (views, reports) = (self.views.clone(), self.reports.clone());
        self.faces.tasks.spawn(async move {
            // Fails only while Barre ends.
            let changed = || drop(reports.try_send(Report::Changed));
            if check_older(&views, account, &changed)
                .await
                .is_ok_and(|more| more)
            {
                changed();
            }
        });
    }
}

/// The error means that nobody could be asked, so it says nothing about the site.
async fn look_up(
    connect: &impl Connect,
    views: &Arc<Vault>,
    site: &str,
) -> Result<Option<Bitmap>, StrangerError> {
    let start = format!("https://{site}/");
    match look_at(connect, views, &start).await {
        // Some answer only under this name, or send everyone to a login.
        Err(_) | Ok(None) => look_at(connect, views, &format!("https://www.{site}/")).await,
        found => found,
    }
}

async fn look_at(
    connect: &impl Connect,
    views: &Arc<Vault>,
    start: &str,
) -> Result<Option<Bitmap>, StrangerError> {
    if let Some(face) = one(connect, views, format!("{start}apple-touch-icon.png")).await? {
        return Ok(Some(face));
    }
    let page = connect.site_file(start.to_owned()).await;
    if let Ok(page) = page {
        let named = views.run(move |views| Ok(views.reader.icons(page).unwrap_or_default()));
        let named = named.await.unwrap_or_default();
        for icon in named.iter().take(3).filter_map(|icon| on_page(start, icon)) {
            // It may be on another server that does not answer.
            if let Ok(Some(face)) = one(connect, views, icon).await {
                return Ok(Some(face));
            }
        }
    }
    one(connect, views, format!("{start}favicon.ico")).await
}

/// `None` if there is no picture that fits.
async fn one(
    connect: &impl Connect,
    views: &Arc<Vault>,
    url: String,
) -> Result<Option<Bitmap>, StrangerError> {
    let file = match connect.site_file(url).await {
        Ok(file) => file,
        Err(StrangerError::Unreachable | StrangerError::Broken) => {
            return Err(StrangerError::Unreachable);
        }
        Err(_) => return Ok(None),
    };
    let face = views.run(move |views| Ok(views.reader.face(file).ok()));
    Ok(face.await.ok().flatten())
}

/// Calls `changed` now and then, so that logos show while it goes on. True if
/// some were proven after the last call.
async fn check_older(
    views: &Arc<Vault>,
    account: AccountId,
    changed: &(impl Fn() + Sync),
) -> Result<bool, SyncError> {
    let found = views.run(move |views| {
        let store = views.store();
        let Some(servers) = store.servers(account)? else {
            return Ok((Vec::new(), ParseOptions::default()));
        };
        let options = checks_of(&servers.imap.host);
        let ids = match options.trusted_authserv.is_empty() {
            true => Vec::new(),
            false => store.unproven(account, LOOK_BACK)?,
        };
        Ok((ids, options))
    });
    let (ids, options) = found.await?;
    let mut any = false;
    // One after the other, so that the mail on screen comes first.
    for (number, id) in ids.into_iter().enumerate() {
        if any && number % SHOW_AFTER == 0 {
            changed();
            any = false;
        }
        let options = options.clone();
        let checked = views.run(move |views| {
            let read = views.read_body(id, options)?;
            let headers = match &read {
                Some(Ok(mail)) => Some(&mail.headers),
                _ => None,
            };
            Ok(views.store().set_proven(id, headers)?)
        });
        any |= checked.await?;
    }
    Ok(any)
}
