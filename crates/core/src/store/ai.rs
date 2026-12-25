//! The AI that the user connected. Apart from the settings, which the window
//! knows: this holds secrets.

use barre_net::{AiAccess, AiConnection, AiModel, AiProvider, ChatGptApp, Renewal};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::accounts::to_json;
use super::{Store, StoreError};

const AI: &str = "ai";
const CHATGPT_APP: &str = "chatgpt_app";
/// Where earlier versions kept a key for Claude.
const OLD_KEY: &str = "ai_key";

#[derive(Serialize, Deserialize)]
struct Kept {
    provider: AiProvider,
    secret: Option<String>,
    renewal: Option<KeptRenewal>,
    account: Option<String>,
    models: Vec<AiModel>,
    model: String,
}

#[derive(Serialize, Deserialize)]
struct KeptRenewal {
    client_id: String,
    token: String,
    expires_at: u64,
}

impl Store {
    pub fn ai(&self) -> Result<Option<AiConnection>, StoreError> {
        let Some(text) = self.setting(AI)?.map(Zeroizing::new) else {
            return self.old_ai();
        };
        // The user can connect it again if it cannot be read.
        Ok(serde_json::from_str::<Kept>(&text).ok().map(open))
    }

    pub fn set_ai(&self, ai: &AiConnection) -> Result<(), StoreError> {
        let access = &ai.access;
        let plain = |secret: &SecretString| secret.expose_secret().to_owned();
        let kept = Kept {
            provider: access.provider,
            secret: access.secret.as_ref().map(plain),
            renewal: access.renewal.as_ref().map(|renewal| KeptRenewal {
                client_id: renewal.client_id.clone(),
                token: plain(&renewal.token),
                expires_at: renewal.expires_at,
            }),
            account: access.account.clone(),
            models: ai.models.clone(),
            model: ai.model.clone(),
        };
        self.set_setting(AI, &Zeroizing::new(to_json(&kept)?))?;
        self.drop_setting(OLD_KEY)
    }

    pub fn forget_ai(&self) -> Result<(), StoreError> {
        self.drop_setting(AI)?;
        self.drop_setting(OLD_KEY)
    }

    /// How ChatGPT knows Barre. It stays after signing out.
    pub fn chatgpt_app(&self) -> Result<Option<ChatGptApp>, StoreError> {
        let text = self.setting(CHATGPT_APP)?;
        Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
    }

    pub fn set_chatgpt_app(&self, app: &ChatGptApp) -> Result<(), StoreError> {
        self.set_setting(CHATGPT_APP, &to_json(app)?)
    }

    fn old_ai(&self) -> Result<Option<AiConnection>, StoreError> {
        let Some(key) = self.setting(OLD_KEY)? else {
            return Ok(None);
        };
        let access = AiAccess {
            provider: AiProvider::Claude,
            secret: Some(SecretString::from(key)),
            renewal: None,
            account: None,
        };
        Ok(AiConnection::new(access, AiProvider::Claude.models()))
    }
}

fn open(kept: Kept) -> AiConnection {
    AiConnection {
        access: AiAccess {
            provider: kept.provider,
            secret: kept.secret.map(SecretString::from),
            renewal: kept.renewal.map(|renewal| Renewal {
                client_id: renewal.client_id,
                token: renewal.token.into(),
                expires_at: renewal.expires_at,
            }),
            account: kept.account,
        },
        models: kept.models,
        model: kept.model,
    }
}
