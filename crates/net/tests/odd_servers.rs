//! Servers that are busy, broken or say things at an unusual moment.
#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use std::time::Duration;

use barre_net::{IdleEvent, ImapSession, MailSession, NetError, UidRange, connect};
use common::imap::{FakeImap, Script, password};

async fn session(script: Script) -> (FakeImap, ImapSession) {
    let fake = FakeImap::start(script).await;
    let session = connect(&fake.server, &password()).await.unwrap();
    (fake, session)
}

/// The parser below us panics on it.
#[tokio::test]
async fn an_answer_that_breaks_the_parser_is_an_error() {
    let answer = "* 1 FETCH (UID 1 INTERNALDATE NIL)\n{tag} OK done\n";
    let (_fake, mut session) = session(Script::new().on("UID FETCH", answer)).await;
    let answer = session.headers(UidRange::From(1)).await.map(drop);
    assert!(matches!(answer, Err(NetError::Odd(_))));
}

/// The log needs it, but nothing from the mail may be in it.
#[tokio::test]
async fn an_unreadable_answer_tells_its_step_and_shape() {
    let answer = "* 1 FETCH (UID 1 BODY[HEADER.FIELDS (FROM)]<0>  \"Mia\")\n{tag} OK done\n";
    let (_fake, mut session) = session(Script::new().on("UID FETCH", answer)).await;
    let error = session.headers(UidRange::From(1)).await.map(drop);
    let Err(NetError::Odd(shape)) = error else {
        panic!("{error:?}");
    };
    let start = "headers: * 9 FETCH (UID 9 BODY[HEADER.FIELDS (aaa)]<9>  \"aaa\")|";
    assert!(shape.starts_with(start), "{shape}");
}

/// Cut, doubled and swapped bytes end in an error or in an answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn damaged_answers_never_panic() {
    let good = "* 3 FETCH (UID 12 FLAGS (\\Seen) RFC822.SIZE 900 INTERNALDATE \
        \" 5-Jan-2026 10:20:30 +0100\" BODY[HEADER.FIELDS (FROM)]<0> {9}\nFrom: a\n)\n\
        * LIST (\\Sent) \"/\" \"Sent\"\n* SEARCH 1 2\n* 4 EXISTS\n* VANISHED 1:3\n";
    let mut state = 7_u32;
    let mut random = |below: usize| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 8) as usize % below
    };
    let mut all = Vec::new();
    for _ in 0..150 {
        let mut bytes = good.as_bytes().to_vec();
        for _ in 0..=random(3) {
            let (at, other) = (random(bytes.len()), random(good.len()));
            match random(3) {
                0 => bytes[at] = good.as_bytes()[other],
                1 => drop(bytes.remove(at)),
                _ => bytes.insert(at, b"(){}\"\\ 0N*"[random(10)]),
            }
        }
        let damaged = String::from_utf8(bytes).unwrap();
        let script = Script::new().drop_on("UID FETCH", &format!("{damaged}{{tag}} OK done\n"));
        all.push(tokio::spawn(async {
            let (_fake, mut session) = session(script).await;
            let _ = session.headers(UidRange::From(1)).await;
        }));
    }
    for one in all {
        one.await.unwrap();
    }
}

/// Barre would ask for a new password although the old one is right.
#[tokio::test]
async fn a_busy_provider_is_no_wrong_password() {
    for busy in [
        "[ALERT] Too many simultaneous connections. (Failure)",
        "[ALERT] Account exceeded command or bandwidth limits. (Failure)",
        "[LIMIT] Too many connections",
        "Temporary authentication failure",
        "Login rate limit reached, try again later",
    ] {
        let script = Script::new().on("AUTHENTICATE", &format!("{{tag}} NO {busy}\n"));
        let fake = FakeImap::start(script).await;
        let error = connect(&fake.server, &password()).await.unwrap_err();
        assert_eq!(error, NetError::Busy, "{busy}");
    }
    // The code says what it is, whatever the words are.
    let wrong = "{tag} NO [AUTHENTICATIONFAILED] Invalid credentials, try again later\n";
    let fake = FakeImap::start(Script::new().on("AUTHENTICATE", wrong)).await;
    let error = connect(&fake.server, &password()).await.unwrap_err();
    assert_eq!(error, NetError::SignInRejected);
}

/// Every mailbox has an inbox. Barre would delete all stored mail otherwise.
#[tokio::test]
async fn a_folder_list_without_an_inbox_is_an_error() {
    for list in [
        "",
        "* LIST () \"/\" \"Sent\"\n",
        "* LIST (\\Noselect) \"/\" \"INBOX\"\n",
        "* LIST (\\NonExistent) \"/\" \"INBOX\"\n",
    ] {
        let script = Script::new().on("LIST", &format!("{list}{{tag}} OK done\n"));
        let (_fake, mut session) = session(script).await;
        let error = session.folders().await.unwrap_err();
        assert!(matches!(error, NetError::Odd(_)));
    }
}

/// A partial snapshot must not be used to reconcile the local store.
#[tokio::test]
async fn the_folder_limit_is_all_or_nothing() {
    let mut list = String::from("* LIST () \"/\" \"INBOX\"\n");
    for i in 1..2_000 {
        list.push_str(&format!("* LIST () \"/\" \"Folder {i}\"\n"));
    }
    let script = |list: &str| Script::new().on("LIST", &format!("{list}{{tag}} OK done\n"));
    let (_fake, mut exact) = session(script(&list)).await;
    assert_eq!(exact.folders().await.unwrap().len(), 2_000);
    list.push_str("* LIST () \"/\" \"One more\"\n");
    let (_fake, mut more) = session(script(&list)).await;
    assert!(matches!(more.folders().await, Err(NetError::Odd(_))));
}

const SELECT: &str = "* 4 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 9] ok\n{tag} OK done\n";

#[tokio::test]
async fn news_around_the_waiting_is_not_lost() {
    let short = Duration::from_millis(300);
    // Before the server starts to wait.
    let before = Script::new()
        .on("SELECT", SELECT)
        .on("IDLE", "* 5 EXISTS\n+ idling\n");
    let (_fake, mut before) = session(before).await;
    before.select("INBOX").await.unwrap();
    assert_eq!(before.idle(short).await.unwrap(), IdleEvent::Changed);
    // The server repeats the number each time. That is no news.
    assert_eq!(before.idle(short).await.unwrap(), IdleEvent::TimedOut);
    // After Barre stopped to wait.
    let after = Script::new()
        .on("SELECT", SELECT)
        .on("IDLE", "+ idling\n")
        .on("DONE", "* 5 EXISTS\n");
    let (_fake, mut after) = session(after).await;
    after.select("INBOX").await.unwrap();
    assert_eq!(after.idle(short).await.unwrap(), IdleEvent::Changed);
}

#[tokio::test]
async fn a_large_message_comes_in_parts() {
    let script = Script::new()
        .on(
            "UID FETCH 5 (UID BODY.PEEK[]<0.4>)",
            "* 1 FETCH (UID 5 BODY[]<0> {4}\nabcd)\n{tag} OK done\n",
        )
        .on(
            "UID FETCH 5 (UID BODY.PEEK[]<4.4>)",
            "* 1 FETCH (UID 5 BODY[]<4> {2}\nef)\n{tag} OK done\n",
        )
        .on(
            "UID FETCH 6 (UID BODY.PEEK[]<4.4>)",
            "* 1 FETCH (UID 6 BODY[]<4> NIL)\n{tag} OK done\n",
        )
        .on(
            "UID FETCH 7 ",
            "* 1 FETCH (UID 7 BODY[] {6}\nabcdef)\n{tag} OK done\n",
        )
        .on(
            "UID FETCH 8 ",
            "* 1 FETCH (UID 8 BODY[]<9> {2}\nab)\n{tag} OK done\n",
        )
        .on(
            "UID FETCH 10 ",
            "* 1 FETCH (UID 10 BODY[] {2}\nab)\n{tag} OK done\n",
        );
    let (_fake, mut session) = session(script).await;
    let first = session.body_part(5, 0, 4).await.unwrap();
    assert_eq!((first.bytes, first.last), (b"abcd".to_vec(), false));
    let second = session.body_part(5, 4, 4).await.unwrap();
    assert_eq!((second.bytes, second.last), (b"ef".to_vec(), true));
    // The message ends exactly where the part does.
    let nothing = session.body_part(6, 4, 4).await.unwrap();
    assert_eq!((nothing.bytes, nothing.last), (Vec::new(), true));
    // A server that does not know parts sends all of it.
    let whole = session.body_part(7, 0, 4).await.unwrap();
    assert_eq!((whole.bytes, whole.last), (b"abcdef".to_vec(), true));
    // Not the part that was asked for.
    let other = session.body_part(8, 0, 4).await.map(drop).unwrap_err();
    assert!(matches!(other, NetError::Odd(_)));
    // If a nonempty whole body arrives for a later piece, do not append
    // the beginning of the message a second time.
    let again = session.body_part(10, 4, 4).await.map(drop);
    assert!(matches!(again, Err(NetError::Odd(_))));
    let gone = session.body_part(9, 0, 4).await.map(drop);
    assert_eq!(gone, Err(NetError::Gone));
}

/// Some servers refuse a line that is too long.
#[tokio::test]
async fn many_scattered_messages_are_asked_for_in_several_commands() {
    let (fake, mut session) = session(Script::new()).await;
    let scattered = (1..=1_000).map(|n| n * 1_000_003).collect();
    session
        .flags(UidRange::List(scattered), None)
        .await
        .unwrap();
    let seen = fake.seen();
    let asked: Vec<_> = seen
        .iter()
        .filter(|line| line.starts_with("UID FETCH"))
        .collect();
    assert!(asked.len() > 1 && asked.iter().all(|line| line.len() < 4_000));
}

/// A hostile server could fill the memory with them.
#[tokio::test]
async fn messages_outside_of_the_question_are_ignored() {
    let script = Script::new()
        .on(
            "SELECT",
            "* 150000 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 150001] ok\n{tag} OK done\n",
        )
        .on("UID SEARCH", "* SEARCH 4 120000 400000\n{tag} OK done\n");
    let (_fake, mut session) = session(script).await;
    session.select("INBOX").await.unwrap();
    assert_eq!(session.uids().await.unwrap(), [4, 120_000, 400_000]);
}

/// Deletions can leave very few messages spread across most of the UID space.
#[tokio::test]
async fn a_sparse_snapshot_costs_one_search_per_message_page() {
    let select =
        "* 100001 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 3000000001] ok\n{tag} OK done\n";
    let mut first = String::from("* SEARCH");
    for id in 1..=100000 {
        first.push_str(&format!(" {id}"));
    }
    first.push_str("\n{tag} OK done\n");
    let script = Script::new()
        .on("SELECT", select)
        .on("UID SEARCH 1:100000", &first)
        .on(
            "UID SEARCH 100001:100001",
            "* SEARCH 3000000000\n{tag} OK done\n",
        )
        .on(
            "UID SEARCH UID 3000000001:*",
            "* SEARCH 3000000000 3000000002\n{tag} OK done\n",
        );
    let (fake, mut session) = session(script).await;
    session.select("INBOX").await.unwrap();
    let ids = session.uids().await.unwrap();
    assert_eq!(ids.len(), 100002);
    assert_eq!(
        ids.get(99999..),
        Some([100000, 3000000000, 3000000002].as_slice())
    );
    assert_eq!(
        fake.seen()
            .iter()
            .filter(|line| line.starts_with("UID SEARCH"))
            .count(),
        3
    );
}

#[tokio::test]
async fn a_changed_or_incomplete_sequence_page_cannot_prune_the_cache() {
    let select =
        "* 100001 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 3000000001] ok\n{tag} OK done\n";
    for answer in [
        "* SEARCH 1 2\n{tag} OK done\n",
        "* 2 EXPUNGE\n* SEARCH 1\n{tag} OK done\n",
    ] {
        let script = Script::new()
            .on("SELECT", select)
            .on("UID SEARCH 1:100000", answer);
        let (_fake, mut session) = session(script).await;
        session.select("INBOX").await.unwrap();
        assert_eq!(session.uids().await, Err(NetError::Busy));
    }
}
