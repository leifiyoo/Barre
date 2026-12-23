use barre_net::NetError;

use crate::protocol::{AccountId, AccountState, MessageId};

/// What an account reports to the engine.
pub(super) enum Report {
    /// The lists changed.
    Changed,
    New(Vec<MessageId>),
    /// The server did not want a change, with its reason.
    Refused(String),
    /// A mail stays in the outbox, with the reason.
    SendFailed(MessageId, String),
    Online(AccountId),
    /// With the reason, if the user can do something about it.
    Offline(AccountId, Option<NetError>),
    /// Something on this computer keeps failing, as a sentence.
    Trouble(String),
    /// The account stops until the user did something. With the number of the
    /// run.
    Stopped(AccountId, u64, AccountState),
}
