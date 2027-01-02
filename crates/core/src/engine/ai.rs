//! Connecting an AI and keeping its sign-in alive.

use barre_net::{AiAccess, AiConnection, AiError, ChatGptApp};
use secrecy::ExposeSecret;

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::log;
use crate::protocol::{Ai, AiLogin, Event};
use crate::store::Store;
use crate::sync::SyncError;

impl<C: Connect> Core<C> {
    /// Tries it and keeps it if it works. With a browser this takes as long as the
    /// user does.
    pub fn connect_ai(&mut self, login: AiLogin) {
        let number = self.asking.next_try();
        let (connect, views) = (self.connect.clone(), self.views.clone());
        let (events, reports) = (self.events.clone(), self.reports.clone());
        self.asking.connect(async move {
            let done = async {
                let app = match login {
                    AiLogin::ChatGpt => {
                        let app = views.run(|views| {
                            let store = views.store();
                            if let Some(app) = store.chatgpt_app()? {
                                return Ok(Some(app));
                            }
                            let app = ChatGptApp::new();
                            if let Some(app) = &app {
                                store.set_chatgpt_app(app)?;
                            }
                            Ok(app)
                        });
                        app.await.map_err(|error| error.to_string())?
                    }
                    // Nobody else hears of it.
                    _ => ChatGptApp::new(),
                };
                let app = app.ok_or("This computer has no random numbers.")?;
                // These fail only while Barre ends.
                let open = |page| drop(events.try_send(Event::OpenBrowser(page)));
                let named = |app| drop(reports.try_send(Report::AiNamed(app)));
                let ai = connect.connect_ai(login, app, open, named).await;
                ai.map_err(|error| error.to_string())
            };
            let _ = match done.await {
                Ok(ai) => reports
                    .try_send(Report::AiConnected(number, Box::new(ai)))
                    .map_err(drop),
                Err(reason) => events.try_send(Event::AiRefused(reason)).map_err(drop),
            };
        });
    }

    pub async fn keep_ai_name(&self, app: ChatGptApp) {
        self.write(move |views| Ok(views.store().set_chatgpt_app(&app)?))
            .await;
    }

    pub async fn ai_connected(&mut self, number: u64, ai: AiConnection) {
        if !self.asking.is_wanted(number) {
            return;
        }
        let shown = Ai::from(&ai);
        if self
            .write(move |views| Ok(views.store().set_ai(&ai)?))
            .await
        {
            self.settings.ai = Some(shown);
        }
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        self.summarize_new();
    }

    pub async fn disconnect_ai(&mut self) {
        self.asking.next_try();
        self.asking.stop_all();
        let old = self.views.run(|views| Ok(views.store().ai()?)).await;
        if self.write(|views| Ok(views.store().forget_ai()?)).await {
            self.settings.ai = None;
            // Another AI is not allowed to read mail until the user says so.
            let mut off = self.settings.clone();
            off.list_summaries = false;
            off.summarize_opened = false;
            self.set_settings(off).await;
        }
        self.emit(Event::Settings(Box::new(self.settings.clone())));
        let Ok(Some(old)) = old else {
            return;
        };
        let (connect, busy) = (self.connect.clone(), self.busy.clone());
        // It ends by itself.
        tokio::spawn(async move {
            if let Err(error) = connect.revoke_ai(old.access).await {
                log::note(&format!("signing out of the AI: {error}"));
            }
            drop(busy);
        });
    }

    pub async fn set_ai_model(&mut self, id: String) {
        let Some(ai) = &mut self.settings.ai else {
            return;
        };
        if !ai.models.iter().any(|model| model.id == id) {
            return;
        }
        ai.model.clone_from(&id);
        self.write(move |views| {
            let store = views.store();
            if let Some(mut ai) = store.ai()? {
                ai.model = id;
                store.set_ai(&ai)?;
            }
            Ok(())
        })
        .await;
        self.emit(Event::Settings(Box::new(self.settings.clone())));
    }

    /// The connected AI, with a sign-in that is still good for a while.
    pub fn opened_ai(&self) -> impl Future<Output = Result<AiConnection, String>> + Send + use<C> {
        let (connect, views) = (self.connect.clone(), self.views.clone());
        let (renewing, busy) = (self.asking.renewing.clone(), self.busy.clone());
        async move {
            // In a task of its own: each renewal works once, so its answer has to be
            // kept even if the question is taken back.
            let work = tokio::spawn(async move {
                let _busy = busy;
                let _alone = renewing.lock().await;
                let ai = views.run(|views| Ok(views.store().ai()?)).await;
                let ai = ai.map_err(|error| error.to_string())?;
                let mut ai = ai.ok_or("Connect an AI in the settings first.")?;
                if ai.access.renewal.as_ref().is_some_and(|one| one.is_due()) {
                    let old = ai.access.clone();
                    let next = connect.renew_ai(ai.access).await;
                    ai.access = next.map_err(|error| error.to_string())?;
                    let access = ai.access.clone();
                    let kept = views.run(move |views| keep_renewed(&views.store(), &old, access));
                    if !kept.await.map_err(|error| error.to_string())? {
                        // The user disconnected in between.
                        let _ = connect.revoke_ai(ai.access).await;
                        return Err(AiError::SignIn.to_string());
                    }
                }
                Ok(ai)
            });
            work.await
                .unwrap_or_else(|_| Err(AiError::Unreachable.to_string()))
        }
    }
}

/// False if the sign-in that was renewed is not the one that is kept any more.
fn keep_renewed(store: &Store, old: &AiAccess, new: AiAccess) -> Result<bool, SyncError> {
    let token = |access: &AiAccess| {
        let renewal = access.renewal.as_ref();
        renewal.map(|renewal| renewal.token.expose_secret().to_owned())
    };
    let kept = store.ai()?.filter(|ai| token(&ai.access) == token(old));
    let Some(mut ai) = kept else {
        return Ok(false);
    };
    ai.access = new;
    store.set_ai(&ai)?;
    Ok(true)
}
