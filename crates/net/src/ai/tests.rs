use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use tokio::sync::oneshot;

use super::*;
use crate::http::tests::serve_with;
use crate::oauth::OAuthError;
use crate::oauth::tests::service::{Fields, fields, get};

type Seen = Arc<Mutex<Vec<String>>>;

/// All services at one place on this computer, which answers with a status and a
/// text to the first line of a request.
async fn at(answer: impl Fn(&str) -> (u16, String) + Send + 'static) -> (Ai, Seen) {
    let (roots, port, seen) = serve_with(move |line, _| {
        let (status, body) = answer(line);
        let size = body.len();
        // It must not be followed with the key. The server hangs up after each answer,
        // so it says so, or the next request may go down the closed line.
        format!(
            "HTTP/1.1 {status} X\r\nLocation: /other\r\nConnection: close\r\n\
             Content-Length: {size}\r\n\r\n{body}"
        )
    })
    .await;
    let mut ai = Ai::trusting(roots);
    ai.host = Some(format!("https://127.0.0.1:{port}"));
    (ai, seen)
}

async fn off_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work).await.unwrap()
}

fn question() -> Question {
    Question {
        task: "Be brief.".into(),
        text: "Hello \"you\"\r\nx-api-key: other".into(),
        effort: Effort::Low,
    }
}

#[test]
fn a_key_cannot_add_a_line() {
    for key in ["", "a b", "a\r\nx: y", "schlüssel", &"a".repeat(600)] {
        let key = SecretString::from(key);
        assert!(matches!(plain(&key), Err(AiError::Key)));
        assert_eq!(bearer(&key).is_ok(), key.expose_secret().len() == 600);
    }
}

#[test]
fn an_unknown_key_goes_nowhere() {
    for key in ["hello", "ghp_123", "SK-1"] {
        let tried = Ai::new().connect_key(&SecretString::from(key));
        assert_eq!(tried.err(), Some(AiError::UnknownKey), "{key}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_key_finds_its_own_service() {
    for (key, provider, asks, header) in [
        (
            "sk-ant-1",
            AiProvider::Claude,
            "GET /v1/models ",
            "x-api-key: sk-ant-1",
        ),
        (
            "sk-proj-1",
            AiProvider::OpenAi,
            "GET /v1/models ",
            "Bearer sk-proj-1",
        ),
        (
            "sk-or-v1-1",
            AiProvider::OpenRouter,
            "GET /key ",
            "Bearer sk-or-v1-1",
        ),
        ("AIza1", AiProvider::Gemini, "GET /models ", "Bearer AIza1"),
    ] {
        let (ai, seen) = at(|_| (200, "{}".into())).await;
        let typed = SecretString::from(format!(" {key}\n"));
        let made = off_thread(move || ai.connect_key(&typed)).await;
        let made = made.ok().unwrap();
        assert_eq!(made.access.provider, provider);
        assert_eq!(made.model, provider.models()[0].id);
        let seen = seen.lock().unwrap();
        assert!(seen[0].starts_with(asks), "{}", seen[0]);
        assert!(seen[0].contains(header), "{}", seen[0]);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_key_is_refused_and_goes_nowhere_else() {
    for (key, status) in [
        ("sk-ant-1", 401),
        ("sk-1", 401),
        ("AIza1", 400),
        ("AIza1", 302),
    ] {
        let (ai, seen) = at(move |_| (status, "{}".into())).await;
        let tried = off_thread(move || ai.connect_key(&SecretString::from(key))).await;
        assert_eq!(tried.err(), Some(AiError::Key));
        assert_eq!(seen.lock().unwrap().len(), 1);
    }
}

const STREAM: &str = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"Hi\"}\n\n\
                      data: {\"type\":\"response.completed\"}\n\n";

/// Every service gives the answer in its own form.
fn hi(line: &str) -> (u16, String) {
    let body = if line.contains("/v1/messages") {
        r#"{"content":[{"type":"text","text":"Hi"}],"stop_reason":"end_turn"}"#
    } else if line.contains("/v1/responses") {
        STREAM
    } else {
        r#"{"choices":[{"message":{"content":"Hi"},"finish_reason":"stop"}]}"#
    };
    (200, body.into())
}

#[tokio::test(flavor = "multi_thread")]
async fn every_service_answers() {
    for provider in [
        AiProvider::Claude,
        AiProvider::OpenAi,
        AiProvider::ChatGpt,
        AiProvider::Gemini,
        AiProvider::OpenRouter,
    ] {
        let (ai, seen) = at(hi).await;
        let secret = Some(SecretString::from("secret"));
        let access = AiAccess {
            provider,
            secret,
            renewal: None,
            account: None,
        };
        let said = off_thread(move || ai.ask(&access, "some-model", &question())).await;
        assert_eq!(said.as_deref(), Ok("Hi"), "{provider:?}");
        let seen = seen.lock().unwrap();
        let (head, body) = seen[0].split_once("\r\n\r\n").unwrap();
        assert!(head.contains("secret") && !head.contains("other"));
        assert!(!body.contains("secret"));
        let body: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(body["model"], "some-model");
        if matches!(provider, AiProvider::OpenAi | AiProvider::ChatGpt) {
            assert_eq!(body["store"], false);
        }
        if provider == AiProvider::OpenRouter {
            assert_eq!(body["provider"]["data_collection"], "deny");
        }
    }
}

/// The address of the page, once Barre opens it.
fn page() -> (impl FnOnce(String) + Send, oneshot::Receiver<String>) {
    let (tell, told) = oneshot::channel();
    (move |page: String| tell.send(page).unwrap(), told)
}

fn asks(page: &str) -> Fields {
    fields(page.split_once('?').unwrap().1)
}

fn port(back: &str) -> u16 {
    url::Url::parse(back).unwrap().port().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn openrouter_gives_a_key_in_the_browser() {
    let (ai, seen) = at(|_| (200, r#"{"key":"sk-or-v1-new"}"#.into())).await;
    let (open, told) = page();
    let task = tokio::spawn(async move { ai.connect_openrouter(open).await });
    let page = told.await.unwrap();
    assert!(page.starts_with("https://openrouter.ai/auth?"));
    let asks = asks(&page);
    let port = port(&asks["callback_url"]);
    // Somebody else on this computer.
    let shown = get(port, "/callback?state=x&code=evil").await;
    assert!(shown.starts_with("HTTP/1.1 404"));
    get(
        port,
        &format!("/callback?state={}&code=good", asks["state"]),
    )
    .await;
    let made = task.await.unwrap().ok().unwrap();
    assert_eq!(made.access.provider, AiProvider::OpenRouter);
    assert_eq!(made.access.secret.unwrap().expose_secret(), "sk-or-v1-new");
    let seen = seen.lock().unwrap();
    assert!(seen[0].starts_with("POST /api/v1/auth/keys "));
    assert!(seen[0].contains("\"code\":\"good\"") && !seen[0].contains("evil"));
}

/// A sign-in with ChatGPT that gives Barre the name `app-1`.
async fn chatgpt(app: ChatGptApp, scope: &'static str, nonce: Option<&'static str>) -> SignIn {
    let expected = Arc::new(Mutex::new(String::new()));
    let given = expected.clone();
    let (ai, seen) = at(move |line| {
        if line.contains("/v1/models") {
            let models = r#"{"models":[{"slug":"hidden","visibility":"hide"},
                {"slug":"gpt-x","display_name":"GPT X","visibility":"list"}]}"#;
            return (200, models.into());
        }
        let nonce = nonce.map_or_else(|| given.lock().unwrap().clone(), str::to_owned);
        let claims = format!(
            r#"{{"iss":"https://auth.openai.com","aud":["app-1"],"exp":99999999999,
                "nonce":"{nonce}","email":"me@example.com"}}"#
        );
        let id = BASE64_URL_SAFE_NO_PAD.encode(claims);
        let body = format!(
            r#"{{"access_token":"access-1","refresh_token":"refresh-1","expires_in":3600,
                "scope":"{scope}","id_token":"a.{id}.b"}}"#
        );
        (200, body)
    })
    .await;
    let (open, told) = page();
    let named = Arc::new(Mutex::new(None));
    let name = named.clone();
    let task = tokio::spawn(async move {
        let keep = move |app| *name.lock().unwrap() = Some(app);
        ai.connect_chatgpt(app, open, keep).await
    });
    let page = told.await.unwrap();
    assert!(page.starts_with("https://auth.openai.com/api/accounts/authorize?"));
    let asks = asks(&page);
    *expected.lock().unwrap() = asks["nonce"].clone();
    let back = format!(
        "/auth/callback?state={}&code=good&client_id=app-1",
        asks["state"]
    );
    get(port(&asks["redirect_uri"]), &back).await;
    let made = task.await.unwrap();
    let named = named.lock().unwrap().clone();
    let seen = seen.lock().unwrap().clone();
    SignIn {
        made,
        asks,
        named,
        seen,
    }
}

struct SignIn {
    made: Result<AiConnection, AiError>,
    asks: Fields,
    named: Option<ChatGptApp>,
    seen: Vec<String>,
}

const GRANTED: &str = "openid chatgpt.tokens.use.direct";

#[tokio::test(flavor = "multi_thread")]
async fn chatgpt_signs_in_with_the_plan_of_the_user() {
    let app = ChatGptApp::new().unwrap();
    let first = chatgpt(app.clone(), GRANTED, None).await;
    assert_eq!(first.asks["client_id"], "dynamic_agent_client");
    assert_eq!(first.asks["agent_name_hint"], "Barre");
    assert_eq!(first.asks["ext_agent_host_id"], app.host_id);
    let named = first.named.unwrap();
    assert_eq!(named.client_id.as_deref(), Some("app-1"));
    assert_eq!(named.host_id, app.host_id);
    let made = first.made.ok().unwrap();
    assert_eq!(made.access.account.as_deref(), Some("me@example.com"));
    assert_eq!(made.models.len(), 1);
    assert_eq!(made.model, "gpt-x");
    assert!(!made.access.renewal.unwrap().is_due());
    let (path, form) = first.seen[0].split_once("\r\n\r\n").unwrap();
    assert!(path.starts_with("POST /api/accounts/oauth/token "));
    assert_eq!(fields(form)["client_id"], "app-1");

    // The next time it comes with its name.
    let again = chatgpt(named, GRANTED, None).await;
    assert_eq!(again.asks["client_id"], "app-1");
    assert!(!again.asks.contains_key("agent_name_hint"));
    assert!(again.made.is_ok() && again.named.is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_in_that_does_not_fit_is_refused() {
    let new = || ChatGptApp::new().unwrap();
    let without = chatgpt(new(), "openid", None).await;
    assert_eq!(without.made.err(), Some(AiError::NotEligible));
    // The name counts even then.
    assert!(without.named.is_some());
    let replayed = chatgpt(new(), GRANTED, Some("old")).await;
    let refused = Some(AiError::Browser(OAuthError::Refused));
    assert_eq!(replayed.made.err(), refused);
    let other = ChatGptApp {
        client_id: Some("app-2".into()),
        ..new()
    };
    let swapped = chatgpt(other, GRANTED, None).await;
    assert_eq!(swapped.made.err(), refused);
    assert!(swapped.seen.is_empty());
}

#[test]
fn each_computer_has_a_number_of_its_own() {
    let (one, two) = (ChatGptApp::new().unwrap(), ChatGptApp::new().unwrap());
    assert_ne!(one.host_id, two.host_id);
    let id = one.host_id.strip_prefix("urn:uuid:").unwrap();
    let parts: Vec<usize> = id.split('-').map(str::len).collect();
    assert_eq!(parts, [8, 4, 4, 4, 12]);
    assert_eq!(id.as_bytes()[14], b'4');
    assert!(b"89ab".contains(&id.as_bytes()[19]));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_in_is_renewed_and_given_back() {
    let access = |expires_at| AiAccess {
        provider: AiProvider::ChatGpt,
        secret: Some(SecretString::from("old")),
        renewal: Some(Renewal {
            client_id: "app-1".into(),
            token: SecretString::from("refresh-1"),
            expires_at,
        }),
        account: Some("me@example.com".into()),
    };
    assert!(access(1).renewal.unwrap().is_due());
    let next = r#"{"access_token":"new","refresh_token":"refresh-2","expires_in":3600}"#;
    let (ai, seen) = at(move |_| (200, next.into())).await;
    let made = off_thread(move || {
        let made = ai.renew(&access(1)).ok().unwrap();
        ai.revoke(&made).unwrap();
        made
    })
    .await;
    assert_eq!(made.secret.unwrap().expose_secret(), "new");
    assert_eq!(made.renewal.unwrap().token.expose_secret(), "refresh-2");
    assert_eq!(made.account.as_deref(), Some("me@example.com"));
    let seen = seen.lock().unwrap().clone();
    assert!(seen[0].contains("refresh_token=refresh-1"));
    assert!(seen[1].starts_with("POST /api/accounts/oauth/revoke "));
    assert!(seen[1].contains("token=refresh-2"));

    let (ai, _) = at(|_| (400, r#"{"error":"invalid_grant"}"#.into())).await;
    let ended = off_thread(move || ai.renew(&access(1)).err()).await;
    assert_eq!(ended, Some(AiError::SignIn));
}

#[tokio::test(flavor = "multi_thread")]
async fn ollama_answers_on_this_computer() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut client, _)) = listener.accept().await {
            // The text of a request may come after its head. Closing before it was
            // read would take the answer back.
            let mut request = Vec::new();
            while !request.starts_with(b"GET ") && !request.ends_with(b"}")
                || !request.windows(4).any(|end| end == b"\r\n\r\n")
            {
                assert_ne!(client.read_buf(&mut request).await.unwrap(), 0);
            }
            let (_, body) = match request.starts_with(b"GET /models ") {
                true => (200, r#"{"data":[{"id":"qwen4:latest"}]}"#.to_owned()),
                false => hi("POST /chat/completions"),
            };
            let size = body.len();
            let answer = format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {size}\r\n\r\n{body}"
            );
            let _ = client.write_all(answer.as_bytes()).await;
            let _ = client.shutdown().await;
        }
    });
    let mut ai = Ai::new();
    ai.host = Some(format!("http://127.0.0.1:{port}"));
    let (made, said) = off_thread(move || {
        let made = ai.connect_ollama().ok().unwrap();
        let said = ai.ask(&made.access, &made.model, &question());
        (made, said)
    })
    .await;
    assert_eq!(made.models[0].name, "qwen4");
    assert_eq!(said.as_deref(), Ok("Hi"));
}
