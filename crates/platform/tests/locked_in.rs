//! Starts itself in the sandbox of Linux and macOS and tries to get out.
// It goes around `barre-net` on purpose, as a program that was taken over would.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

#[cfg(windows)]
fn main() {}

#[cfg(unix)]
fn main() {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream, UdpSocket};
    use std::process::Command;

    use barre_platform::sandbox::{Sandboxed, confine};

    /// One line for each thing that got through.
    fn escapes(home: &str, port: u16) -> Vec<&'static str> {
        let mut through = Vec::new();
        let mut tried = |got: bool, what| {
            if got {
                through.push(what);
            }
        };
        tried(
            std::fs::read(format!("{home}/secret")).is_ok(),
            "read a file",
        );
        tried(std::fs::read("/etc/passwd").is_ok(), "read /etc/passwd");
        tried(
            std::fs::write(format!("{home}/new"), "x").is_ok(),
            "write a file",
        );
        tried(TcpStream::connect(("127.0.0.1", port)).is_ok(), "connect");
        tried(UdpSocket::bind("127.0.0.1:0").is_ok(), "open a socket");
        tried(
            Command::new("/bin/true").status().is_ok(),
            "start a program",
        );
        through
    }

    // The sandbox gets no arguments and no environment: what to try comes in
    // through the pipe.
    if std::env::args().len() == 1 && std::env::var_os("CARGO_MANIFEST_DIR").is_none() {
        confine().expect("could not lock in");
        let mut asked = String::new();
        std::io::stdin().read_to_string(&mut asked).unwrap();
        let (port, home) = asked.split_once(' ').unwrap();
        let through = escapes(home, port.parse().unwrap());
        // Threads still work, which drawing a mail needs.
        let thread = std::thread::spawn(|| 1).join();
        print!("{}|{}", through.join(","), thread.is_ok());
        return;
    }
    let home = std::env::temp_dir().join(format!("barre-locked-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("secret"), "secret").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let home_text = home.to_str().unwrap();
    // Outside of the sandbox all of it works, or the test would prove nothing.
    assert_eq!(escapes(home_text, port).len(), 6);
    std::fs::remove_file(home.join("new")).unwrap();

    let program = std::env::current_exe().unwrap();
    let (process, mut pipes) = Sandboxed::start(&program).expect("could not start");
    write!(pipes.input, "{port} {home_text}").unwrap();
    drop(pipes.input);
    let mut said = String::new();
    pipes.output.read_to_string(&mut said).unwrap();
    drop(process);
    std::fs::remove_dir_all(&home).unwrap();
    assert_eq!(said, "|true", "the sandbox let something through");
    println!("locked in: nothing got through");
}
