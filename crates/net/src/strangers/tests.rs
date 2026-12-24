use std::collections::HashMap;
use std::io::Write;
use std::net::{IpAddr, TcpListener};
use std::sync::Mutex;
use std::thread;

use rcgen::{CertifiedKey, generate_simple_self_signed};
use rustls::pki_types::PrivateKeyDer;
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use ureq::tls::Certificate;

use super::*;

/// Names in memory. Every address that passes the check leads to one server on
/// this computer.
pub struct Net {
    names: HashMap<&'static str, Vec<&'static str>>,
    server: SocketAddr,
}

impl Net {
    pub fn resolve(
        &self,
        uri: &Uri,
        mut empty: ResolvedSocketAddrs,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let host = uri.host().unwrap().trim_matches(['[', ']']);
        let known = self.names.get(host).cloned();
        let addresses = known.or_else(|| host.parse::<IpAddr>().is_ok().then(|| vec![host]));
        for address in addresses.ok_or(Error::HostNotFound)? {
            empty.push(SocketAddr::new(address.parse().unwrap(), PORT));
        }
        Ok(empty)
    }

    pub fn door(&self, mut empty: ResolvedSocketAddrs) -> ResolvedSocketAddrs {
        empty.push(self.server);
        empty
    }
}

type Seen = Arc<Mutex<Vec<String>>>;

/// Answers each request with what `answer` makes of its first line.
fn serve(answer: impl Fn(&str) -> Vec<u8> + Send + 'static) -> (Strangers, Seen) {
    let names = [
        "list.example",
        "home.example",
        "mixed.example",
        "odd.example",
    ];
    let CertifiedKey { cert, signing_key } =
        generate_simple_self_signed(names.map(ToOwned::to_owned)).unwrap();
    let key = PrivateKeyDer::Pkcs8(signing_key.serialize_der().into());
    let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(vec![cert.der().clone()], key)
        .unwrap();
    let config = Arc::new(config);
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let server = listener.local_addr().unwrap();
    let seen = Seen::default();
    let log = seen.clone();
    thread::spawn(move || {
        for client in listener.incoming() {
            let tls = ServerConnection::new(config.clone()).unwrap();
            let mut client = StreamOwned::new(tls, client.unwrap());
            let mut request = String::new();
            let mut some = [0; 4096];
            // The head and, for a POST, the body after it.
            while !request.contains("\r\n\r\n")
                || (request.starts_with("POST") && request.ends_with("\r\n\r\n"))
            {
                match client.read(&mut some) {
                    Ok(size) if size > 0 => {
                        request.push_str(&String::from_utf8_lossy(&some[..size]));
                    }
                    _ => break,
                }
            }
            let answer = answer(request.lines().next().unwrap_or_default());
            log.lock().unwrap().push(request);
            let _ = client.write_all(&answer);
            client.conn.send_close_notify();
            let _ = client.flush();
        }
    });
    let root = Certificate::from_der(cert.der()).to_owned();
    let net = Net {
        names: HashMap::from([
            ("list.example", vec!["93.184.215.14"]),
            ("home.example", vec!["192.168.178.1"]),
            ("mixed.example", vec!["93.184.215.14", "127.0.0.1"]),
            ("odd.example", vec!["::ffff:127.0.0.1"]),
        ]),
        server,
    };
    let roots = RootCerts::new_with_certs(&[root]);
    (Strangers::with(roots, Names::Test(net)), seen)
}

fn file(content: &[u8]) -> Vec<u8> {
    let size = content.len();
    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n");
    [head.as_bytes(), content].concat()
}

fn moved(to: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 302 Found\r\nLocation: {to}\r\nSet-Cookie: id=7\r\n\
         Content-Length: 0\r\nConnection: close\r\n\r\n"
    )
    .into_bytes()
}

#[test]
fn a_picture_arrives_and_nothing_about_the_user_leaves() {
    let (web, seen) = serve(|line| match line.contains("/start") {
        true => moved("https://list.example/end"),
        false => file(b"picture"),
    });
    let got = web.picture("https://list.example/start?id=1#part");
    assert_eq!(got.as_deref(), Ok(b"picture".as_slice()));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    for request in seen.iter() {
        assert!(!request.contains('#'));
        for line in request.lines().skip(1).filter(|line| !line.is_empty()) {
            let name = line.split(':').next().unwrap().to_lowercase();
            let known = ["host", "accept", "user-agent", "accept-encoding"];
            assert!(known.contains(&name.as_str()), "{line}");
        }
        assert!(!request.to_lowercase().contains("barre"));
    }
}

#[test]
fn addresses_that_are_not_on_the_internet_are_refused() {
    let (web, seen) = serve(|_| file(b"secret"));
    for url in [
        "http://list.example/a",
        "https://list.example:8443/a",
        "https://user@list.example/a",
        "file:///c:/secret",
        "nonsense",
        "https://127.0.0.1/a",
        "https://2130706433/a",
        "https://0x7f.1/a",
        "https://[::1]/a",
        "https://home.example/a",
        "https://mixed.example/a",
        "https://odd.example/a",
    ] {
        assert_eq!(web.picture(url), Err(StrangerError::NotAllowed), "{url}");
        assert_eq!(web.one_click(url), Err(StrangerError::NotAllowed), "{url}");
    }
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn a_redirect_is_checked_like_the_first_address() {
    for to in [
        "http://list.example/b",
        "https://home.example/b",
        "https://192.168.178.1/b",
        "https://list.example:22/b",
    ] {
        let (web, seen) = serve(move |_| moved(to));
        let got = web.picture("https://list.example/a");
        assert_eq!(got, Err(StrangerError::NotAllowed), "{to}");
        assert_eq!(seen.lock().unwrap().len(), 1, "{to}");
    }
}

#[test]
fn a_picture_that_is_too_large_or_missing_is_refused() {
    let limit = usize::try_from(LARGEST_PICTURE).unwrap();
    for (size, fits) in [(limit, true), (limit + 1, false)] {
        let (web, _) = serve(move |_| file(&vec![7; size]));
        let got = web.picture("https://list.example/a").map(|got| got.len());
        let wanted = if fits {
            Ok(size)
        } else {
            Err(StrangerError::TooLarge)
        };
        assert_eq!(got, wanted);
    }
    let (web, _) = serve(|_| b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n".to_vec());
    let got = web.picture("https://list.example/a");
    assert_eq!(got, Err(StrangerError::Refused));
    let gone = web.picture("https://nobody.example/a");
    assert_eq!(gone, Err(StrangerError::Unreachable));
}

#[test]
fn unsubscribing_sends_one_request_and_follows_nothing() {
    let (web, seen) = serve(|_| file(b""));
    assert_eq!(web.one_click("https://list.example/u?id=1"), Ok(()));
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 1);
    assert!(seen[0].starts_with("POST /u?id=1 "));
    assert!(seen[0].ends_with("\r\n\r\nList-Unsubscribe=One-Click"));
    assert!(!seen[0].to_lowercase().contains("cookie"));

    let (web, seen) = serve(|_| moved("https://list.example/page"));
    let got = web.one_click("https://list.example/u");
    assert_eq!(got, Err(StrangerError::Refused));
    assert_eq!(seen.lock().unwrap().len(), 1);
}

#[test]
fn a_site_learns_only_that_somebody_asks() {
    let (web, seen) = serve(|_| file(&[7; 600 * 1024]));
    let start = web.site_file("https://list.example/").unwrap();
    // The rest of a long page does not matter.
    assert_eq!(start.len(), 512 * 1024);
    let request = seen.lock().unwrap().join("\n").to_lowercase();
    assert!(
        !request.contains("barre") && !request.contains("cookie"),
        "{request}"
    );
    assert_eq!(
        web.site_file("http://list.example/"),
        Err(StrangerError::NotAllowed)
    );
    assert_eq!(
        web.site_file("https://192.168.0.1/"),
        Err(StrangerError::NotAllowed)
    );
}

#[test]
fn an_icon_is_looked_for_where_the_page_says() {
    let page = "https://home.example/start/";
    for (named, url) in [
        ("/a.png", Some("https://home.example/a.png")),
        ("b.png", Some("https://home.example/start/b.png")),
        ("//cdn.example/c.png", Some("https://cdn.example/c.png")),
        ("http://home.example/d.png", None),
        ("data:image/png;base64,AAAA", None),
        ("https://home.example:8443/e.png", None),
    ] {
        assert_eq!(on_page(page, named).as_deref(), url, "{named}");
    }
}
