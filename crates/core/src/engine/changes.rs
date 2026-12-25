//! What the user does to messages: it shows at once, and the server hears later.

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{
    AccountId, Event, Flag, FolderChange, FolderId, MessageId, Notice, Role, Ticket, View,
};
use crate::store::{Moved, Moves, Target};
use crate::sync::{Job, Vault};

/// What `Command::Undo` takes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Undo {
    Move(Vec<Moved>),
    /// A sender was blocked, and their mail moved.
    Block(String, Vec<Moved>),
    Send(MessageId, Ticket),
    Snooze(Vec<MessageId>),
}

impl<C: Connect> Core<C> {
    pub async fn set_flag(&mut self, ids: Vec<MessageId>, flag: Flag, on: bool) {
        let done = self.write(move |views| Ok(views.store().flag(&ids, flag, on)?));
        if done.await {
            self.push();
            self.refresh_soon();
        }
    }

    pub async fn read_all(&mut self, folders: Vec<FolderId>) {
        let done = self.write(move |views| Ok(views.store().read_all(&folders)?));
        if done.await {
            self.push();
            self.refresh().await;
        }
    }

    /// `what` it is called afterwards, such as "Archived".
    /// Nothing of this goes to the server.
    pub async fn mute(&mut self, ids: Vec<MessageId>, on: bool) {
        let work = move |views: &Vault| Ok(views.store().set_muted(&ids, on)?);
        if self.write(work).await {
            self.show_rows().await;
            self.show_conversation().await;
        }
    }

    pub async fn relocate(&mut self, ids: Vec<MessageId>, target: Target, what: &str) {
        let (shown, view) = (self.shown(), self.view.clone());
        let moves = self.views.run(move |views| {
            let mut store = views.store();
            let ids = store.put_away(&ids, &view)?;
            Ok(store.shift(&ids, shown, target)?)
        });
        match moves.await {
            Ok(moves) => self.relocated(moves, target, what).await,
            Err(error) => self.fail(&error),
        }
    }

    /// Into the trash. What is there already is deleted for good, but only while
    /// the trash is on screen: there the user was asked first.
    pub async fn delete(&mut self, ids: Vec<MessageId>) {
        let (shown, view) = (self.shown(), self.view.clone());
        let target = Target::Role(Role::Trash);
        let moves = self.views.run(move |views| {
            let mut store = views.store();
            let ids = store.put_away(&ids, &view)?;
            let ids = store.trash_outgoing(&ids)?;
            let trashed = store.in_trash(&ids, shown)?;
            let mut kept = false;
            for (id, folder) in &trashed {
                match view == View::AllTrash || shown == Some(*folder) {
                    true => store.remove_messages(&[*id], *folder)?,
                    false => kept = true,
                }
            }
            let others = ids.into_iter();
            let others: Vec<_> = others
                .filter(|id| !trashed.iter().any(|(trashed, _)| trashed == id))
                .collect();
            Ok((store.shift(&others, shown, target)?, kept))
        });
        match moves.await {
            Ok((moves, kept)) => {
                self.relocated(moves, target, "Moved to trash").await;
                if kept {
                    self.say("It is in the trash already. Delete it there.");
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    /// For good, so there is nothing to undo.
    pub async fn empty_trash(&mut self, folder: FolderId) {
        let done = self.write(move |views| Ok(views.store().empty_trash(folder)?));
        if done.await {
            // It could name a message that is gone now.
            self.undo = None;
            self.push();
            self.refresh().await;
        }
    }

    /// Folders change on the server first, so it needs a connection.
    pub fn change_folder(&self, account: AccountId, change: FolderChange) {
        let jobs = self.running.get(&account).map(|one| &one.jobs);
        let sent = !self.offline.contains(&account)
            && jobs.is_some_and(|jobs| jobs.try_send(Job::Folder(change)).is_ok());
        if !sent {
            self.say("Folders can only be changed while the account is connected.");
        }
    }

    async fn relocated(&mut self, moves: Moves, target: Target, what: &str) {
        if moves.without_folder {
            self.say(match target {
                Target::Role(Role::Archive) => "This account has no archive folder.",
                Target::Role(Role::Trash) => {
                    "This account has no trash folder, so nothing was deleted."
                }
                Target::Role(Role::Spam) => "This account has no spam folder.",
                _ => "A message cannot move to a folder of another account.",
            });
        }
        if !moves.moved.is_empty() {
            self.undo = Some(Undo::Move(moves.moved));
            self.emit(Event::Undoable {
                what: what.into(),
                sent: None,
            });
        }
        self.push();
        self.refresh().await;
    }

    pub async fn undo(&mut self) {
        let done = match self.undo.take() {
            None => return,
            Some(Undo::Move(moved)) => {
                self.write(move |views| Ok(views.store().shift_back(&moved)?))
                    .await
            }
            Some(Undo::Block(sender, moved)) => {
                self.unblock(&sender).await;
                self.write(move |views| Ok(views.store().shift_back(&moved)?))
                    .await
            }
            Some(Undo::Snooze(ids)) => {
                let done = self
                    .write(move |views| Ok(views.store().unsnooze(&ids)?))
                    .await;
                self.plan_wake().await;
                done
            }
            Some(Undo::Send(id, ticket)) => {
                let taken = self
                    .views
                    .run(move |views| Ok(views.store().take_back(id)?));
                match taken.await {
                    Ok(true) => {
                        self.emit(Event::Notice(Notice::TakenBack(ticket)));
                        true
                    }
                    Ok(false) => {
                        self.say("This mail is already on its way.");
                        false
                    }
                    Err(error) => {
                        self.fail(&error);
                        false
                    }
                }
            }
        };
        if done {
            self.push();
            self.refresh().await;
        }
    }

    /// The folder that is open, if it is one.
    fn shown(&self) -> Option<FolderId> {
        match self.view {
            View::Folder(id) => Some(id),
            _ => None,
        }
    }

    /// Lets every account look for something to tell its server. Whatever does
    /// not get through is found again when the connection is back.
    pub fn push(&self) {
        for one in self.running.values() {
            let _ = one.jobs.try_send(Job::Push);
        }
    }
}
