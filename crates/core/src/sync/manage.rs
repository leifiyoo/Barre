//! Creates, renames and deletes folders on the server.

use barre_net::MailSession;

use super::{Mailbox, SyncError};
use crate::protocol::{FolderChange, FolderId, Role};
use crate::store::FolderPlace;

impl<S: MailSession> Mailbox<S> {
    /// Does it on the server and takes over the folders from there.
    pub(super) async fn change_folder(&mut self, change: FolderChange) -> Result<(), SyncError> {
        match change {
            FolderChange::Create(name) => self.session.create_folder(&name).await?,
            FolderChange::Rename(id, name) => {
                let Some(place) = self.own_folder(id).await? else {
                    return Ok(());
                };
                self.leave().await?;
                let path = self.session.rename_folder(&place.path, &name).await?;
                self.vault
                    .run(move |vault| Ok(vault.store().rename_folder(id, &path)?))
                    .await?;
            }
            FolderChange::Delete(id) => {
                // Mail that was moved out of it must arrive first, or it would
                // be deleted with the folder.
                self.push_all(&|| {}).await?;
                let Some(place) = self.own_folder(id).await? else {
                    return Ok(());
                };
                self.leave().await?;
                self.session.delete_folder(&place.path).await?;
            }
        }
        let account = self.account;
        let folders = self.session.folders().await?;
        self.vault
            .run(move |vault| Ok(vault.store().set_folders(account, &folders)?))
            .await?;
        self.found.any = true;
        Ok(())
    }

    /// A folder of this account that the user made. The inbox, the trash and the
    /// others with a role are not to be touched.
    async fn own_folder(&mut self, id: FolderId) -> Result<Option<FolderPlace>, SyncError> {
        let account = self.account;
        let place = self
            .vault
            .run(move |vault| Ok(vault.store().place(id)?))
            .await?;
        Ok(place.filter(|place| place.account == account && place.role.is_none()))
    }

    /// Some servers do not change a folder that is open.
    async fn leave(&mut self) -> Result<(), SyncError> {
        let account = self.account;
        let places = self
            .vault
            .run(move |vault| Ok(vault.store().places(account)?))
            .await?;
        let inbox = places.iter().find(|place| place.role == Some(Role::Inbox));
        if let Some(inbox) = inbox {
            self.select(&inbox.path).await?;
        }
        Ok(())
    }
}
