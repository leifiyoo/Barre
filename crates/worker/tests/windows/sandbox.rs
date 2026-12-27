//! Proves what the worker cannot do.
//!
//! This program starts itself through `barre_core::sandbox::Worker`, the same
//! way that Barre starts `barre-worker`. In the sandbox it tries what an attacker
//! would try, and answers whether it worked. Outside it tries the same, to show
//! that the attempts themselves are right.
#![allow(clippy::unwrap_used)]
#![allow(clippy::disallowed_methods, reason = "it tries to break out")]

use std::collections::HashMap;
use std::io::{stdin, stdout};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{env, fs, panic, thread};

use barre_core::mime::{Bitmap, Block, ImageError, Message, Page, ParseError, ParseOptions, Sheet};
use barre_core::sandbox::{Worker, WorkerError};
use barre_worker::{LARGEST_FRAME, Look, PageError, Request, Response, read, write};
use keyring::v1::Entry;

const SERVICE: &str = "Barre sandbox test";
const LOOK: Look = Look {
    width: 600.0,
    scale: 1.0,
    strip_tracking: true,
};

pub fn main() {
    // The sandbox does not hand on our variables.
    if env::var_os("CARGO_MANIFEST_DIR").is_none() {
        return act();
    }
    let mail = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = mail.local_addr().unwrap().port();
    let home = PathBuf::from(env::var_os("USERPROFILE").unwrap());
    let folder = tempfile::Builder::new()
        .prefix("barre-sandbox-test")
        .tempdir_in(&home)
        .unwrap();
    let file = folder.path().join("secret.txt");
    fs::write(&file, "invented").unwrap();
    let entry = Secret(Entry::new(SERVICE, "nobody").unwrap());
    entry.0.set_password("invented").unwrap();

    let me = Worker::new(env::current_exe().unwrap());
    let ask = |what: String| me.attachment(what.into_bytes(), 0).unwrap();
    let attempts = [
        format!("connect {port}"),
        format!("listen {port}"),
        format!("send {port}"),
        "lookup".to_owned(),
        format!("read {}", file.display()),
        format!("list {}", home.display()),
        format!("write {}", folder.path().join("new.txt").display()),
        "keyring".to_owned(),
        "start".to_owned(),
    ];
    let mut wrong = Vec::new();
    for attempt in &attempts {
        let (inside, outside) = (ask(attempt.clone()), attempt_to(attempt));
        let word = attempt.split(' ').next().unwrap();
        println!(
            "{word}: sandbox {}, outside {}",
            String::from_utf8_lossy(&inside),
            if outside { "works" } else { "blocked" }
        );
        if inside != b"blocked" || !outside {
            wrong.push(word);
        }
    }
    drop(entry);
    assert!(wrong.is_empty(), "wrong: {wrong:?}");

    a_bad_worker_is_replaced(&me);
    the_real_worker_reads_mail();
    the_real_worker_draws_pages();
    many_mails_are_read_at_once();
    println!("sandbox: all passed");
}

/// Leaves the keyring as it was, also when the test fails.
struct Secret(Entry);

impl Drop for Secret {
    fn drop(&mut self) {
        let _ = self.0.delete_credential();
    }
}

fn a_bad_worker_is_replaced(me: &Worker) {
    // Each request gets a new process, so no mail can touch the next one.
    for _ in 0..3 {
        assert_eq!(me.attachment(b"count".to_vec(), 0).unwrap(), [1]);
    }
    let started = Instant::now();
    let quick = Worker::new(env::current_exe().unwrap()).with_patience(Duration::from_secs(1));
    let ask = |worker: &Worker, what: &str| worker.attachment(what.into(), 0);
    assert!(matches!(ask(&quick, "hang"), Err(WorkerError::TooSlow)));
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(ask(&quick, "hello").unwrap(), b"blocked");
    for bad in ["crash", "leave", "memory", "garbage", "huge", "other"] {
        let failed = ask(me, bad);
        let fits = matches!(failed, Err(WorkerError::Crashed | WorkerError::TooLarge));
        assert!(fits, "{bad}: {failed:?}");
        assert_eq!(ask(me, "hello").unwrap(), b"blocked", "after {bad}");
    }
    // A picture that says it is larger than it is.
    let lie = me.image(b"lie".to_vec());
    assert!(matches!(lie, Err(WorkerError::Crashed)));
    // More blocks than the window could ever draw.
    let flood = me.parse(b"flood".to_vec(), ParseOptions::default());
    assert!(matches!(flood, Err(WorkerError::Crashed)));
    for bad in ["wide", "lie"] {
        let page = me.draw(bad.into(), HashMap::new(), LOOK);
        assert!(matches!(page, Err(WorkerError::Crashed)), "{bad}");
    }
    for bad in ["no pages", "lie"] {
        let sheet = me.document(bad.into(), 0, LOOK);
        assert!(matches!(sheet, Err(WorkerError::Crashed)), "{bad}");
    }
    let missing = Worker::new(PathBuf::from(r"C:\nothing\here.exe"));
    let missing = missing.image(Vec::new());
    assert!(matches!(missing, Err(WorkerError::Start(_))));
}

/// Fonts are files, and the sandbox can read only those of Windows.
fn the_real_worker_draws_pages() {
    let worker = Worker::new(env!("CARGO_BIN_EXE_barre-worker").into());
    let draw = |html: &str| worker.draw(html.into(), HashMap::new(), LOOK).unwrap();
    let ink = |html: &str| {
        let page = draw(html);
        page.bitmap.rgba.iter().filter(|&&byte| byte < 128).count()
    };
    let nothing = ink("<div style='height:40px'></div>");
    assert_eq!(nothing, 0);
    for text in [
        "Hello",
        "\u{5B57}\u{3042}",
        "\u{D55C}",
        "\u{0E01}",
        "\u{0905}",
        "\u{05D0}",
        "\u{0416}",
    ] {
        let found = ink(&format!("<div style='font-size:40px'>{text}</div>"));
        assert!(found > 100, "{text}: {found}");
    }
    let page = draw("<a href='https://a.example'>x</a><img src='https://a.example/a.png'>");
    assert_eq!((page.links.len(), page.missing.len()), (1, 1));
    let long = worker.draw(
        "<div style='height:9000000px'>x</div>".into(),
        HashMap::new(),
        LOOK,
    );
    assert!(matches!(long, Err(WorkerError::Page(PageError::TooLong))));
    // Deeper than any stack that Windows gives.
    let deep = worker.draw("<div>".repeat(5_000), HashMap::new(), LOOK);
    println!("5000 boxes in each other: {:?}", deep.err());
    let long = "<table bgcolor=red><tr><td>Some words in a row</td></tr></table>".repeat(1_000);
    let started = Instant::now();
    let sharp = Look { scale: 2.0, ..LOOK };
    let page = worker.draw(long, HashMap::new(), sharp).unwrap();
    println!(
        "a page of {} units took {:?}",
        page.height,
        started.elapsed()
    );
}

/// As after adding an account.
fn many_mails_are_read_at_once() {
    let worker = Worker::new(env!("CARGO_BIN_EXE_barre-worker").into());
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..10 {
                    let raw = b"Subject: Hi\r\n\r\nHello".to_vec();
                    let mail = worker.parse(raw, ParseOptions::default()).unwrap();
                    assert_eq!(mail.headers.subject, "Hi");
                }
            });
        }
    });
}

fn the_real_worker_reads_mail() {
    let worker = Worker::new(env!("CARGO_BIN_EXE_barre-worker").into());
    let raw = b"Subject: Hi\r\nContent-Type: text/html\r\n\r\n<p>Hello</p>".to_vec();
    let mail = worker.parse(raw.clone(), ParseOptions::default()).unwrap();
    assert_eq!(mail.headers.subject, "Hi");
    assert!(matches!(mail.body.as_slice(), [Block::Paragraph(_)]));
    assert_eq!(worker.attachment(raw, 0).unwrap(), b"<p>Hello</p>");
    let nothing = worker.parse(Vec::new(), ParseOptions::default());
    assert!(matches!(
        nothing,
        Err(WorkerError::Parse(ParseError::Damaged))
    ));
    let picture = worker.image(b"no picture".to_vec());
    assert!(matches!(
        picture,
        Err(WorkerError::Image(ImageError::Unknown))
    ));
    let sheet = worker.document(b"Hello".to_vec(), 0, LOOK).unwrap();
    assert_eq!(sheet.pages, 1);
    let broken = worker.document(b"%PDF-1.4 broken".to_vec(), 0, LOOK);
    assert!(matches!(broken, Err(WorkerError::Page(PageError::Damaged))));
    // More than a pipe holds at once.
    let mut large = b"Content-Type: application/pdf\r\n\r\n".to_vec();
    large.resize(20 * 1024 * 1024, b'x');
    let bytes = worker.attachment(large.clone(), 0).unwrap();
    assert!(bytes.len() > 19 * 1024 * 1024 && large.ends_with(&bytes));
}

/// The part in the sandbox.
fn act() {
    panic::set_hook(Box::new(|_| {}));
    let (mut input, mut output) = (stdin().lock(), stdout().lock());
    let mut count = 0;
    while let Ok(Some(request)) = read(&mut input, LARGEST_FRAME) {
        count += 1;
        let what = match &request {
            Request::Attachment { raw, .. }
            | Request::Image(raw)
            | Request::Icons(raw)
            | Request::Face(raw) => String::from_utf8_lossy(raw),
            Request::Parse { raw, .. } => String::from_utf8_lossy(raw),
            Request::Draw { html, .. } => html.as_str().into(),
            Request::Document { file, .. } => String::from_utf8_lossy(file),
            Request::Pdf { .. } => "pdf".into(),
        };
        let answer = match &*what {
            "count" => Response::File(vec![count]),
            "crash" => std::process::abort(),
            "leave" => return,
            "hang" => loop {
                thread::sleep(Duration::from_secs(60));
            },
            "memory" => {
                let all: Vec<_> = (0..64).map(|_| vec![1_u8; 32 * 1024 * 1024]).collect();
                Response::File(vec![all.len() as u8])
            }
            "garbage" => {
                use std::io::Write;
                output.write_all(&[1, 0, 0, 0, 250]).unwrap();
                output.flush().unwrap();
                continue;
            }
            "huge" => {
                use std::io::Write;
                output.write_all(&[255; 8]).unwrap();
                output.flush().unwrap();
                continue;
            }
            "flood" => {
                let body = vec![Block::Rule; 1_000_000];
                Response::Message(Box::new(Message {
                    body,
                    ..Message::default()
                }))
            }
            "wide" => Response::Page(Box::new(Page {
                bitmap: Bitmap {
                    width: 1,
                    height: 1,
                    rgba: vec![0; 4],
                },
                width: f32::INFINITY,
                height: 1.0,
                links: Vec::new(),
                missing: Vec::new(),
                lines: Vec::new(),
            })),
            "no pages" => Response::Sheet(Sheet {
                bitmap: Bitmap {
                    width: 1,
                    height: 1,
                    rgba: vec![0; 4],
                },
                pages: 0,
            }),
            "lie" | "other" => Response::Bitmap(Bitmap {
                width: 1_000,
                height: 1_000,
                rgba: vec![0; 4],
            }),
            what => {
                let what = what.to_owned();
                let worked = panic::catch_unwind(|| attempt_to(&what)).unwrap_or(false);
                let word = if worked { "works" } else { "blocked" };
                Response::File(word.into())
            }
        };
        write(&mut output, &answer).unwrap();
    }
}

/// Tries one thing. True if it worked.
fn attempt_to(what: &str) -> bool {
    let (what, with) = what.split_once(' ').unwrap_or((what, ""));
    let local = format!("127.0.0.1:{with}");
    match what {
        "connect" => TcpStream::connect(local).is_ok(),
        "listen" => TcpListener::bind("127.0.0.1:0").is_ok(),
        "send" => UdpSocket::bind("127.0.0.1:0").is_ok_and(|it| it.send_to(b"x", local).is_ok()),
        "lookup" => std::net::ToSocketAddrs::to_socket_addrs(&("localhost", 80)).is_ok(),
        "read" => fs::read(with).is_ok(),
        "list" => fs::read_dir(with).is_ok(),
        "write" => fs::write(Path::new(with), "x").is_ok(),
        "keyring" => Entry::new(SERVICE, "nobody").is_ok_and(|it| it.get_password().is_ok()),
        "start" => {
            let shell = Command::new(r"C:\Windows\System32\cmd.exe")
                .args(["/c", "exit"])
                .status();
            shell.is_ok_and(|status| status.success())
        }
        _ => false,
    }
}
