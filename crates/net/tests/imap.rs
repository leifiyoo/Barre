#![allow(clippy::unwrap_used, reason = "only tests use it")]

mod common;

use barre_net::{
    Flags, FolderState, ImapSession, Login, MailSession, NetError, Role, UidRange, connect,
};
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
    assert_eq!(error, NetError::Unreachable);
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
         BODY[HEADER.FIELDS (FROM SUBJECT)] {{{}}}\n{raw})\n* 4 EXISTS\n{{tag}} OK done\n",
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
    assert_eq!(session_.uids().await.unwrap_err(), NetError::Protocol);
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
async fn a_body_is_read_whole() {
    let script = Script::new().on(
        "UID FETCH 5 ",
        "* 1 FETCH (UID 5 BODY[] {7}\n12345\n)\n{tag} OK done\n",
    );
    let (_fake, mut session) = session(script).await;
    assert_eq!(session.body(5).await.unwrap(), b"12345\r\n");
    assert_eq!(session.body(6).await.unwrap_err(), NetError::Gone);
}

#[tokio::test]
async fn a_body_over_50_mb_is_refused_before_it_is_read() {
    let script = Script::new().on("UID FETCH", "* 1 FETCH (UID 5 BODY[] {60000000}\nabc");
    let (_fake, mut session) = session(script).await;
    assert_eq!(session.body(5).await.unwrap_err(), NetError::TooLarge);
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
