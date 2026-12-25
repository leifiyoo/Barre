pub(crate) mod service;

use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use tokio::net::TcpStream;
use tokio::sync::oneshot;

use super::flow::authorize_within;
use super::*;
use service::{Fields, at_service, fields, get, visit};

const GOOD: &str = r#"{"access_token":"access-1","refresh_token":"refresh-1",
    "expires_in":3599,"token_type":"Bearer","scope":"openid https://mail.google.com/"}"#;

fn google() -> OAuthProvider {
    OAuthProvider::google("client-1", Some("client-secret"))
}

/// The page that the browser is sent to, and the port that Barre listens on.
struct Page {
    asks: Fields,
    port: u16,
}

type SignIn = tokio::task::JoinHandle<Result<Tokens, OAuthError>>;

async fn start(provider: &OAuthProvider, patience: Duration) -> (SignIn, Page) {
    let (tell, told) = oneshot::channel();
    let provider = provider.clone();
    let task = tokio::spawn(async move {
        let open = |page: String| tell.send(page).unwrap();
        authorize_within(patience, &provider, "me@example.com", open).await
    });
    let page = told.await.unwrap();
    let asks = fields(page.split_once('?').unwrap().1);
    let port = asks["redirect_uri"].rsplit(':').next().unwrap();
    let port = port.parse().unwrap();
    (task, Page { asks, port })
}

const LONG: Duration = Duration::from_secs(20);

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_in_with_google_gives_tokens() {
    let claims = BASE64_URL_SAFE_NO_PAD.encode(r#"{"email":"me@example.com"}"#);
    let good = GOOD.replacen('{', &format!(r#"{{"id_token":"a.{claims}.b","#), 1);
    let (provider, seen) = at_service(google(), &[(200, &good)]).await;
    let (task, page) = start(&provider, LONG).await;
    let ask = |name: &str| page.asks[name].as_str();
    assert_eq!(ask("client_id"), "client-1");
    assert_eq!(ask("response_type"), "code");
    assert_eq!(ask("scope"), "https://mail.google.com/ openid email");
    assert_eq!(ask("login_hint"), "me@example.com");
    assert_eq!(ask("code_challenge_method"), "S256");
    assert!(ask("redirect_uri").starts_with("http://127.0.0.1:"));
    assert!(ask("state").len() >= 20);
    assert!(!page.asks.values().any(|value| value == "client-secret"));

    let back = format!("/?state={}&code=4%2Fcode&scope=x", ask("state"));
    let shown = get(page.port, &back).await;
    assert!(shown.starts_with("HTTP/1.1 200"));
    assert!(shown.contains("Go back to Barre.") && !shown.contains("code"));
    let tokens = task.await.unwrap().ok().unwrap();
    assert_eq!(tokens.access.expose_secret(), "access-1");
    assert_eq!(tokens.refresh.unwrap().expose_secret(), "refresh-1");
    assert_eq!(tokens.email.as_deref(), Some("me@example.com"));
    let life = tokens.expires_at.duration_since(SystemTime::now()).unwrap();
    assert!((3500..3600).contains(&life.as_secs()));

    let seen = seen.lock().unwrap().clone();
    let [(path, sent)] = &seen[..] else {
        panic!("{} requests", seen.len());
    };
    assert_eq!(path, "/token");
    assert_eq!(sent["code"], "4/code");
    assert_eq!(sent["client_secret"], "client-secret");
    assert_eq!(sent["redirect_uri"], ask("redirect_uri"));
    let challenge = Sha256::digest(sent["code_verifier"].as_bytes());
    assert_eq!(
        BASE64_URL_SAFE_NO_PAD.encode(challenge),
        ask("code_challenge")
    );
    // Nobody else can come in later.
    assert!(TcpStream::connect(("127.0.0.1", page.port)).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn microsoft_gets_no_secret_and_its_own_way_back() {
    let good = GOOD.replace(
        "openid https://mail.google.com/",
        "IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send",
    );
    let (provider, seen) = at_service(OAuthProvider::microsoft("client-2"), &[(200, &good)]).await;
    let (task, page) = start(&provider, LONG).await;
    assert!(page.asks["redirect_uri"].starts_with("http://localhost:"));
    assert!(page.asks["scope"].contains("offline_access"));
    get(page.port, &format!("/?code=c&state={}", page.asks["state"])).await;
    assert!(task.await.unwrap().is_ok());
    assert!(!seen.lock().unwrap()[0].1.contains_key("client_secret"));
}

/// Any program on this computer can call. It must neither get in nor end the
/// wait.
#[tokio::test(flavor = "multi_thread")]
async fn strangers_are_sent_away_and_the_wait_goes_on() {
    let (provider, seen) = at_service(google(), &[(200, GOOD)]).await;
    let (task, page) = start(&provider, LONG).await;
    let state = &page.asks["state"];
    // A browser opens a connection ahead of time and says nothing.
    let silent = TcpStream::connect(("127.0.0.1", page.port)).await.unwrap();
    let long = "a".repeat(20_000);
    for target in [
        "/?code=evil&state=wrong".to_owned(),
        "/?code=evil".into(),
        "/?error=access_denied&state=".into(),
        "/favicon.ico".into(),
        format!("/other?code=evil&state={state}"),
        format!("/?state={state}"),
        "/?%ff%fe&&&=".into(),
    ] {
        let answer = get(page.port, &target).await;
        assert!(answer.starts_with("HTTP/1.1 404"), "{target}: {answer}");
    }
    for request in [
        format!("POST /?code=evil&state={state} HTTP/1.1\r\n\r\n"),
        format!("GET /?code={long}&state={state} HTTP/1.1\r\n\r\n"),
        "\u{0}\u{1}\r\n\r\n".into(),
        "\r\n\r\n".into(),
    ] {
        assert!(!visit(page.port, &request).await.contains(" 200 "));
    }
    assert!(!task.is_finished() && seen.lock().unwrap().is_empty());
    get(page.port, &format!("/?code=right&state={state}")).await;
    assert!(task.await.unwrap().is_ok());
    assert_eq!(seen.lock().unwrap()[0].1["code"], "right");
    drop(silent);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_in_the_browser_and_no_answer_end_the_wait() {
    let (provider, seen) = at_service(google(), &[(200, GOOD)]).await;
    for (error, wanted) in [
        ("access_denied", OAuthError::Denied),
        ("server_error", OAuthError::Refused),
    ] {
        let (task, page) = start(&provider, LONG).await;
        let back = format!("/?error={error}&state={}", page.asks["state"]);
        assert!(get(page.port, &back).await.contains("not signed in"));
        assert_eq!(task.await.unwrap().err(), Some(wanted));
    }
    let (task, page) = start(&provider, Duration::from_millis(50)).await;
    assert_eq!(task.await.unwrap().err(), Some(OAuthError::TimedOut));
    assert!(TcpStream::connect(("127.0.0.1", page.port)).await.is_err());
    // The user gave up in Barre.
    let (task, page) = start(&provider, LONG).await;
    task.abort();
    let _ = task.await;
    assert!(TcpStream::connect(("127.0.0.1", page.port)).await.is_err());
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn without_mail_access_there_is_no_token() {
    let less = GOOD.replace("https://mail.google.com/", "email");
    let (provider, seen) = at_service(google(), &[(200, &less)]).await;
    let (task, page) = start(&provider, LONG).await;
    get(page.port, &format!("/?code=c&state={}", page.asks["state"])).await;
    assert_eq!(task.await.unwrap().err(), Some(OAuthError::NoMailAccess));
    // Revoking would end other sign-ins of the same person too.
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn every_mail_scope_has_to_be_granted() {
    let list = |all: &[&str]| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
    let microsoft = OAuthProvider::microsoft("c");
    assert!(google().grants_mail(None));
    assert!(!google().grants_mail(Some(&list(&["", "/"]))));
    assert!(!microsoft.grants_mail(Some(&list(&["IMAP.AccessAsUser.All"]))));
    assert!(!microsoft.grants_mail(Some(&list(&["User.All", "SMTP.Send"]))));
    let both = list(&["imap.accessasuser.all", "smtp.send"]);
    assert!(microsoft.grants_mail(Some(&both)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_token_is_renewed_or_the_user_has_to_sign_in_again() {
    let old = SecretString::from("refresh-1");
    let without = r#"{"access_token":"access-2","token_type":"bearer"}"#;
    let (provider, seen) = at_service(google(), &[(200, without), (200, GOOD)]).await;
    let tokens = refresh(&provider, &old).await.ok().unwrap();
    assert_eq!(tokens.access.expose_secret(), "access-2");
    // The old one stays valid.
    assert!(tokens.refresh.is_none());
    assert!(tokens.expires_at > SystemTime::now());
    assert!(
        refresh(&provider, &old)
            .await
            .ok()
            .unwrap()
            .refresh
            .is_some()
    );
    let sent = seen.lock().unwrap()[0].1.clone();
    assert_eq!(sent["grant_type"], "refresh_token");
    assert_eq!(sent["refresh_token"], "refresh-1");

    for (status, body, wanted) in [
        (400, r#"{"error":"invalid_grant"}"#, OAuthError::Expired),
        (
            400,
            r#"{"error":"interaction_required"}"#,
            OAuthError::Expired,
        ),
        (401, r#"{"error":"invalid_client"}"#, OAuthError::Refused),
        (503, "<html>Sorry", OAuthError::Unreachable),
        (
            500,
            r#"{"error":"internal_failure"}"#,
            OAuthError::Unreachable,
        ),
        (429, r#"{"error":"rate_limit"}"#, OAuthError::Unreachable),
        (200, "<html>Sign in to the hotel", OAuthError::Unreachable),
        (200, "", OAuthError::Unreachable),
        (302, "", OAuthError::Unreachable),
    ] {
        let (provider, _) = at_service(google(), &[(status, body)]).await;
        let error = refresh(&provider, &old).await.err();
        assert_eq!(error, Some(wanted), "{status} {body}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_service_with_another_certificate_gets_nothing() {
    let (provider, seen) = at_service(google(), &[(200, GOOD)]).await;
    let agent = google().agent;
    let provider = OAuthProvider { agent, ..provider };
    let old = SecretString::from("refresh-1");
    assert_eq!(
        refresh(&provider, &old).await.err(),
        Some(OAuthError::Unreachable)
    );
    assert_eq!(revoke(&provider, &old).await, Err(OAuthError::Unreachable));
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn signing_out_revokes_where_that_is_possible() {
    let old = SecretString::from("refresh-1");
    let answers = [
        (200, "{}"),
        (400, r#"{"error":"invalid_token"}"#),
        (500, ""),
    ];
    let (provider, seen) = at_service(google(), &answers).await;
    assert_eq!(revoke(&provider, &old).await, Ok(()));
    // It is gone already.
    assert_eq!(revoke(&provider, &old).await, Ok(()));
    assert_eq!(revoke(&provider, &old).await, Err(OAuthError::Refused));
    // Not in the address, where it could end up in a log.
    assert_eq!(seen.lock().unwrap()[0].0, "/revoke");
    let (provider, seen) = at_service(OAuthProvider::microsoft("c"), &[(200, "")]).await;
    assert_eq!(revoke(&provider, &old).await, Ok(()));
    assert!(seen.lock().unwrap().is_empty());
}
