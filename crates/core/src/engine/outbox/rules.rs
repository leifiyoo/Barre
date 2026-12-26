//! Who gets a mail, when it is tried again and who keeps the copy.

use barre_net::{NetError, SendError};

use crate::store::{Copy, Delay, Envelope};

/// Everybody who gets the mail, once.
pub(super) fn recipients(envelope: &Envelope) -> Vec<String> {
    let people = &envelope.people;
    let mut all = Vec::new();
    for one in people.to.iter().chain(&people.cc).chain(&people.bcc) {
        // It was checked before the mail was taken over. If not, the server
        // refuses it and names it.
        let address = barre_mime::mailbox(one).unwrap_or_else(|_| one.email.clone());
        if !all.contains(&address) {
            all.push(address);
        }
    }
    all
}

/// Whether trying again later can help.
pub(super) fn delay(error: &SendError) -> Option<Delay> {
    match error {
        SendError::Later(_) | SendError::Net(NetError::Busy) => Some(Delay::Server),
        SendError::Net(NetError::Unreachable | NetError::Timeout) | SendError::Stopped => {
            Some(Delay::Network)
        }
        _ => None,
    }
}

/// Seconds until the next try: half a minute at first, 15 minutes at most.
pub(super) fn pause(tries: u32) -> i64 {
    (30 << tries.min(5)).min(15 * 60)
}

/// These put a mail into the sent folder themselves. A second copy from Barre
/// would show it twice.
pub(in crate::engine) fn copy_at(host: &str) -> Copy {
    let host = host.to_ascii_lowercase();
    match host.as_str() {
        "smtp.gmail.com" | "smtp.googlemail.com" => Copy::Theirs,
        _ => Copy::Ours,
    }
}
