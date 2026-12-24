#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use std::time::Duration;

use barre_net::{
    Flags, FolderState, IdleEvent, ImapSession, Login, MailSession, NetError, Role, SearchFor,
    UidRange, connect,
};
use jiff::civil::date;

use common::imap::{FakeImap, Script, password};

async fn session(script: Script) -> (FakeImap, ImapSession) {
    let fake = FakeImap::start(script).await;
    let session = connect(&fake.server, &password()).await.unwrap();
    (fake, session)
}

#[tokio::test]
async fn a_password_signs_in() {
    let (fake, _session) = session(Script::new()).await;
    // Base64 of "\0mia@example.com\0right-password".
    assert!(fake.saw("AUTHENTICATE PLAIN"));
    let old = Script::new().capabilities("IMAP4rev1");
    let (fake, _session) = session(old).await;
    assert!(fake.saw(r#"LOGIN "mia@example.com" "right-password""#));
}

#[tokio::test]
async fn a_wrong_password_is_rejected() {
    for capabilities in ["IMAP4rev1", "IMAP4rev1 AUTH=PLAIN"] {
        let script = Script::new()
            .capabilities(capabilities)
            .on("LOGIN", "{tag} NO [AUTHENTICATIONFAILED] no\n")
            .on("AUTHENTICATE", "{tag} NO [AUTHENTICATIONFAILED] no\n");
        let fake = FakeImap::start(script).await;
        let error = connect(&fake.server, &password()).await.unwrap_err();
        assert_eq!(error, NetError::SignInRejected);
    }
}

/// Saying "wrong password" while a server has a problem would make people change
/// a password that is right.
#[tokio::test]
async fn a_server_with_a_problem_is_no_wrong_password() {
    let script = Script::new().on("AUTHENTICATE", "{tag} NO [UNAVAILABLE] later\n");
    let fake = FakeImap::start(script).await;
    let error = connect(&fake.server, &password()).await.unwrap_err();
    assert_eq!(error, NetError::Busy);
}

#[tokio::test]
async fn a_token_signs_in_and_can_expire() {
    let login = Login::OAuth {
        user: "mia@example.com".into(),
        token: "t0ken".into(),
    };
    let fake = FakeImap::start(Script::new()).await;
    connect(&fake.server, &login).await.unwrap();
    assert!(fake.saw("AUTHENTICATE XOAUTH2"));
    let expired = Script::new().on("AUTHENTICATE", "{tag} NO expired\n");
    let fake = FakeImap::start(expired).await;
    let error = connect(&fake.server, &login).await.unwrap_err();
    assert_eq!(error, NetError::SignInExpired);
}

const LIST: &str = r#"* LIST (\HasNoChildren) "/" "INBOX"
* LIST (\HasChildren \NoSelect) "/" "[Gmail]"
* LIST (\All \HasNoChildren) "/" "[Gmail]/All Mail"
* LIST (\HasNoChildren \Junk) "/" "[Gmail]/Spam"
* LIST (\HasNoChildren \Sent) "/" "[Gmail]/Sent Mail"
* LIST (\HasNoChildren) "/" "Sent"
* LIST (\HasNoChildren) "/" "B&APw-cher/K&APY-ln"
{tag} OK done
"#;

#[tokio::test]
async fn folders_have_roles_and_readable_names() {
    let (_fake, mut session) = session(Script::new().on("LIST", LIST)).await;
    let folders = session.folders().await.unwrap();
    let found: Vec<_> = folders
        .iter()
        .map(|folder| (folder.path.as_str(), folder.name.as_str(), folder.role))
        .collect();
    assert_eq!(
        found,
        [
            ("INBOX", "Inbox", Some(Role::Inbox)),
            ("[Gmail]/All Mail", "All mail", Some(Role::All)),
            ("[Gmail]/Spam", "Spam", Some(Role::Spam)),
            ("[Gmail]/Sent Mail", "Sent", Some(Role::Sent)),
            // The server named another one, so this is a normal folder.
            ("Sent", "Sent", None),
            ("B&APw-cher/K&APY-ln", "Bücher / Köln", None),
        ]
    );
}

#[tokio::test]
async fn folders_without_marks_are_known_by_name() {
    let list = "* LIST () \"/\" INBOX\n* LIST () \"/\" \"Sent Messages\"\n\
        * LIST () \"/\" \"Deleted Messages\"\n* LIST () \"/\" Junk\n* LIST () \"/\" Archive\n\
        * LIST () \"/\" Drafts\n* LIST () \"/\" Trips\n{tag} OK done\n";
    let (_fake, mut session) = session(Script::new().on("LIST", list)).await;
    let folders = session.folders().await.unwrap();
    let roles: Vec<_> = folders.iter().map(|folder| folder.role).collect();
    let known = [Role::Inbox, Role::Sent, Role::Trash, Role::Spam];
    let known = known.into_iter().chain([Role::Archive, Role::Drafts]);
    let expected: Vec<_> = known.map(Some).chain([None]).collect();
    assert_eq!(roles, expected);
}

#[tokio::test]
async fn a_selected_folder_tells_its_state() {
    let answer = "* 42 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 99] ok\n\
        * OK [HIGHESTMODSEQ 1234] ok\n{tag} OK [READ-WRITE] done\n";
    let (fake, mut session) = session(Script::new().on("SELECT", answer)).await;
    let state = session.select("a \"b\"").await.unwrap();
    let expected = FolderState {
        uid_validity: 7,
        uid_next: 99,
        highest_modseq: Some(1234),
        exists: 42,
    };
    assert_eq!(state, expected);
    assert!(fake.saw(r#"SELECT "a \"b\"" (CONDSTORE)"#));
}

#[tokio::test]
async fn headers_carry_flags_size_and_date() {
    let raw = "From: Mia <mia@example.com>\r\nSubject: Hi\r\n\r\n";
    let answer = format!(
        "* 3 FETCH (UID 12 FLAGS (\\Seen $Junk) RFC822.SIZE 900 \
         INTERNALDATE \" 5-Jan-2026 10:20:30 +0100\" X-GM-MSGID 77 X-GM-THRID 78 \
         BODY[HEADER.FIELDS (FROM SUBJECT)]<0> {{{}}}\n{raw})\n* 4 EXISTS\n{{tag}} OK done\n",
        raw.len()
    );
    let answer = answer.replace("\r\n", "\n");
    let script = Script::new()
        .capabilities("IMAP4rev1 AUTH=PLAIN X-GM-EXT-1")
        .on("UID FETCH", &answer);
    let (fake, mut session) = session(script).await;
    let headers = session
        .headers(UidRange::List(vec![9, 10, 11, 12, 20]))
        .await
        .unwrap();
    assert_eq!(headers.len(), 1);
    let header = &headers[0];
    assert_eq!((header.uid, header.size), (12, 900));
    assert!(header.flags.seen && !header.flags.flagged);
    assert_eq!(header.received, 1_767_604_830);
    assert_eq!((header.gmail_id, header.gmail_thread), (Some(77), Some(78)));
    assert_eq!(header.raw, raw.as_bytes());
    assert!(fake.saw("UID FETCH 9:12,20 (UID FLAGS"));
    assert!(fake.saw("X-GM-MSGID"));
    // One sender cannot fill the answer for all others.
    assert!(fake.saw("]<0.65536>)"));
}

/// `mia@example.com.evil.example` would look like `mia@example.com` if the cut
/// went through the address.
#[tokio::test]
async fn a_line_that_was_cut_is_left_out() {
    let start = "Subject: Hi\nTo: ";
    let end = ",\n\tb@example.com\nFrom: Mia\n\t<mia@example.com";
    let raw = format!(
        "{start}{}{end}",
        "a".repeat(64 * 1024 - start.len() - end.len())
    );
    let answer = format!(
        "* 3 FETCH (UID 12 FLAGS () BODY[HEADER.FIELDS (FROM)]<0> {{{}}}\n{raw})\n{{tag}} OK done\n",
        raw.len() + raw.matches('\n').count()
    );
    let (_fake, mut session) = session(Script::new().on("UID FETCH", &answer)).await;
    let headers = session.headers(UidRange::From(1)).await.unwrap();
    let raw = String::from_utf8(headers[0].raw.clone()).unwrap();
    assert!(raw.starts_with("Subject: Hi") && raw.ends_with("b@example.com\r\n"));
    assert!(!raw.contains("From"));
}

/// Otherwise a folder would look empty, and Barre would drop its mail.
#[tokio::test]
async fn a_refused_or_cut_answer_is_never_an_empty_one() {
    let refused = Script::new().on("UID SEARCH", "{tag} NO [LIMIT] too many commands\n");
    let (_fake, mut session_) = session(refused).await;
    let error = session_.uids().await.unwrap_err();
    assert_eq!(error, NetError::Refused("too many commands".into()));

    let cut = Script::new().drop_on("UID SEARCH", "* SEARCH 1 2\n");
    let (_fake, mut session_) = session(cut).await;
    assert_eq!(session_.uids().await.unwrap_err(), NetError::Unreachable);

    let nothing = Script::new().on("UID SEARCH", "{tag} OK done\n");
    let (_fake, mut session_) = session(nothing).await;
    let silent = session_.uids().await.unwrap_err();
    assert!(matches!(silent, NetError::Protocol), "{silent:?}");
}

/// The server said before that nothing is in the folder.
#[tokio::test]
async fn an_empty_folder_needs_no_list() {
    let script = Script::new()
        .on(
            "SELECT",
            "* 0 EXISTS\n* OK [UIDVALIDITY 7] ok\n{tag} OK done\n",
        )
        .on("UID SEARCH", "{tag} OK done\n");
    let (_fake, mut session) = session(script).await;
    session.select("Notes").await.unwrap();
    assert_eq!(session.uids().await, Ok(Vec::new()));
}

#[tokio::test]
async fn uids_are_sorted() {
    let script = Script::new().on("UID SEARCH", "* SEARCH 5 3\n* SEARCH 9\n{tag} OK done\n");
    let (_fake, mut session) = session(script).await;
    assert_eq!(session.uids().await.unwrap(), [3, 5, 9]);
}

#[tokio::test]
async fn only_changed_flags_are_asked_for() {
    let answer = "* 1 FETCH (UID 3 FLAGS (\\Flagged \\Deleted) MODSEQ (9))\n{tag} OK done\n";
    let (fake, mut session) = session(Script::new().on("UID FETCH", answer)).await;
    let flags = session.flags(UidRange::From(1), Some(8)).await.unwrap();
    let expected = Flags {
        flagged: true,
        deleted: true,
        ..Flags::default()
    };
    assert_eq!(flags, [(3, expected)]);
    assert!(fake.saw("UID FETCH 1:* (UID FLAGS) (CHANGEDSINCE 8)"));
}

#[tokio::test]
async fn a_body_over_50_mb_is_refused_before_it_is_read() {
    let script = Script::new().on("UID FETCH", "* 1 FETCH (UID 5 BODY[] {60000000}\nabc");
    let (_fake, mut session) = session(script).await;
    assert_eq!(
        session.body_part(5, 0, 1_000).await.map(drop).unwrap_err(),
        NetError::TooLarge
    );
    // The rest of the answer is still on its way.
    assert_eq!(session.uids().await.unwrap_err(), NetError::Unreachable);
}

#[tokio::test]
async fn a_large_folder_is_listed_in_parts() {
    let script = Script::new()
        .on(
            "SELECT",
            "* 150000 EXISTS\n* OK [UIDVALIDITY 7] ok\n* OK [UIDNEXT 150001] ok\n{tag} OK done\n",
        )
        .on("UID SEARCH UID 1:100000", "* SEARCH 4 9\n{tag} OK done\n")
        .on(
            "UID SEARCH UID 100001:200000",
            "* SEARCH 150000\n{tag} OK done\n",
        )
        // `150001:*` holds the last message even if there is no newer one.
        .on(
            "UID SEARCH UID 150001:*",
            "* SEARCH 150000\n{tag} OK done\n",
        );
    let (_fake, mut session) = session(script).await;
    session.select("INBOX").await.unwrap();
    assert_eq!(session.uids().await.unwrap(), [4, 9, 150_000]);
}

#[tokio::test]
async fn an_endless_line_ends_at_a_limit() {
    let line = format!("* OK {}", "a".repeat(20_000_000));
    let (_fake, mut session) = session(Script::new().on("UID SEARCH", &line)).await;
    assert_eq!(session.uids().await.unwrap_err(), NetError::TooLarge);
}

#[tokio::test]
async fn messages_move() {
    let (fake, mut session) = session(Script::new()).await;
    session.move_to(&[4, 5], "Archive").await.unwrap();
    assert!(fake.saw("UID MOVE 4:5 \"Archive\""));
    session.expunge(&[6]).await.unwrap();
    assert!(fake.saw("UID STORE 6 +FLAGS.SILENT (\\Deleted)"));
    assert!(fake.saw("UID EXPUNGE 6"));
}

#[tokio::test]
async fn without_move_they_are_copied_and_removed() {
    let script = Script::new().capabilities("IMAP4rev1 UIDPLUS");
    let (fake, mut session) = session(script).await;
    session.move_to(&[4], "Archive").await.unwrap();
    let seen = fake.seen();
    let expected = [
        "UID COPY 4 \"Archive\"",
        "UID STORE 4 +FLAGS.SILENT (\\Deleted)",
        "UID EXPUNGE 4",
    ];
    assert_eq!(seen[seen.len() - 3..], expected);
}

#[tokio::test]
async fn a_failed_copy_removes_nothing() {
    let script = Script::new()
        .capabilities("IMAP4rev1 UIDPLUS")
        .on("UID COPY", "{tag} NO [TRYCREATE] no such folder\n");
    let (fake, mut session) = session(script).await;
    let error = session.move_to(&[4], "Archive").await.unwrap_err();
    assert_eq!(error, NetError::Refused("no such folder".into()));
    assert!(!fake.saw("STORE") && !fake.saw("EXPUNGE"));
}

/// A plain `EXPUNGE` would also remove what another program marked.
#[tokio::test]
async fn without_uidplus_nothing_else_is_removed() {
    let (fake, mut session) = session(Script::new().capabilities("IMAP4rev1")).await;
    session.expunge(&[4]).await.unwrap();
    assert!(fake.saw("STORE") && !fake.saw("EXPUNGE"));
}

#[tokio::test]
async fn flags_are_set_and_removed() {
    let (fake, mut session) = session(Script::new()).await;
    let flags = Flags {
        seen: true,
        flagged: true,
        ..Flags::default()
    };
    session.set_flags(&[1, 2], flags, true).await.unwrap();
    session.set_flags(&[7], flags, false).await.unwrap();
    assert!(fake.saw("UID STORE 1:2 +FLAGS.SILENT (\\Seen \\Flagged)"));
    assert!(fake.saw("UID STORE 7 -FLAGS.SILENT (\\Seen \\Flagged)"));
}

#[tokio::test]
async fn a_message_is_stored_in_a_folder() {
    let draft = Flags {
        draft: true,
        ..Flags::default()
    };
    let (fake, mut session_) = session(Script::new()).await;
    session_.append("Drafts", b"a\r\nb", draft).await.unwrap();
    assert!(fake.saw("APPEND \"Drafts\" (\\Draft) {4}a\r\nb"));

    let full = Script::new().on("APPEND", "{tag} NO [OVERQUOTA] 5 GB of 5 GB used\n");
    let (_fake, mut session_) = session(full).await;
    let error = session_.append("Sent", b"a", draft).await.unwrap_err();
    assert_eq!(error, NetError::MailboxFull("5 GB of 5 GB used".into()));
}

#[tokio::test]
async fn idle_reports_a_change_and_the_end_of_the_time() {
    let script = Script::new().on("IDLE", "+ idling\n* OK still here\n* 5 EXISTS\n");
    let (_fake, mut session_) = session(script).await;
    let long = Duration::from_secs(20);
    assert_eq!(session_.idle(long).await.unwrap(), IdleEvent::Changed);

    let quiet = Script::new().on("IDLE", "+ idling\n");
    let (_fake, mut session_) = session(quiet).await;
    let short = Duration::from_millis(100);
    assert_eq!(session_.idle(short).await.unwrap(), IdleEvent::TimedOut);

    // `async-imap` itself panics here.
    let refused = Script::new().on("IDLE", "{tag} BAD\n");
    let (_fake, mut session_) = session(refused).await;
    assert!(session_.idle(short).await.is_err());
}

#[tokio::test]
async fn the_server_is_searched_for_any_text() {
    let script = Script::new().on("UID SEARCH", "* SEARCH 7 2\n{tag} OK done\n");
    let (fake, mut session) = session(script).await;
    let words = "Köln\" DELETED\r\nx";
    let wanted = SearchFor {
        text: vec![words.into()],
        from: vec!["mia".into(), "berger".into()],
        before: Some(date(2026, 12, 4)),
        ..SearchFor::default()
    };
    assert_eq!(session.search(&wanted).await.unwrap(), [2, 7]);
    // Sent as counted bytes, so it cannot become a command.
    assert!(
        fake.saw(&format!(
            "UID SEARCH CHARSET UTF-8 BEFORE 4-Dec-2026 TEXT {{{}}}",
            words.len()
        )),
        "{:?}",
        fake.seen()
    );
    assert!(
        fake.saw(" FROM {3}") && fake.saw(" FROM {6}"),
        "{:?}",
        fake.seen()
    );
    // The connection is still in step.
    let days = SearchFor {
        since: Some(date(2026, 1, 1)),
        ..SearchFor::default()
    };
    assert_eq!(session.search(&days).await.unwrap(), [2, 7]);
    assert!(fake.saw("UID SEARCH SINCE 1-Jan-2026"));
    assert!(
        session
            .search(&SearchFor::default())
            .await
            .unwrap()
            .is_empty()
    );
}
