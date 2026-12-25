use barre_net::{AiConnection, ChatGptApp, NetError};

use super::add::Checked;
use super::find::Elsewhere;
use crate::protocol::{AccountId, AccountState, MessageId};

/// What an account reports to the engine.
pub(super) enum Report {
    /// The lists changed.
    Changed,
    New(Vec<MessageId>),
    /// The server did not want a change, with its reason.
    Refused(String),
    Online(AccountId),
    /// With the reason, if the user can do something about it.
    Offline(AccountId, Option<NetError>),
    /// Something on this computer keeps failing, as a sentence.
    Trouble(String),
    /// The account stops until the user did something. With the number of the
    /// run.
    Stopped(AccountId, u64, AccountState),
    /// A sign-in was checked. With the number of the check.
    Checked(u64, Box<Checked>),
    /// The servers were searched.
    Searched(Elsewhere),
    /// The user asked for new mail. With the accounts that gave no answer.
    Refreshed(Vec<AccountId>),
    /// ChatGPT gave Barre a name on this computer.
    AiNamed(ChatGptApp),
    /// An AI works. With the number of the try.
    AiConnected(u64, Box<AiConnection>),
}
