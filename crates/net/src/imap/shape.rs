//! What an answer looks like, without what it says.
//!
//! A server that Barre does not understand is somebody else's mailbox, so nobody
//! can look at its answer. The log gets the shape, which is enough to repeat it.

use crate::NetError;

/// Words of the protocol. Everything else could be from a mail or a folder.
const WORDS: [&str; 35] = [
    "FETCH",
    "UID",
    "FLAGS",
    "BODY",
    "HEADER",
    "FIELDS",
    "RFC822",
    "SIZE",
    "INTERNALDATE",
    "MODSEQ",
    "NIL",
    "LIST",
    "LSUB",
    "SEARCH",
    "ESEARCH",
    "STATUS",
    "EXISTS",
    "RECENT",
    "EXPUNGE",
    "VANISHED",
    "CAPABILITY",
    "ENABLED",
    "OK",
    "NO",
    "BAD",
    "BYE",
    "PREAUTH",
    "UIDVALIDITY",
    "UIDNEXT",
    "HIGHESTMODSEQ",
    "NOMODSEQ",
    "PERMANENTFLAGS",
    "UNSEEN",
    "ALERT",
    "Seen",
];
const LONGEST: usize = 300;
/// Longer runs are cut, so that not even the length of a word is told.
const RUN: usize = 3;

/// The start of an answer that the parser refused. `error` is the text of
/// `async-imap`, with the answer between quotes at its end.
pub(crate) fn of_refused(error: &str) -> String {
    match error.split_once(" during parsing of \"") {
        Some((_, answer)) => shape(&unescaped(answer)),
        None => "no answer".into(),
    }
}

/// Takes back what `{:?}` did to the text, as far as it matters here.
fn unescaped(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text.chars();
    // What is far behind the start would be cut anyway.
    while let Some(c) = rest.next().filter(|_| plain.len() < 100_000) {
        plain.push(match c {
            '\\' => match rest.next() {
                Some('r') => '\r',
                Some('n') => '\n',
                Some(other) => other,
                None => break,
            },
            c => c,
        });
    }
    plain
}

fn shape(answer: &str) -> String {
    let mut shape = String::new();
    let mut word = String::new();
    // The last sign has no meaning. It only ends the last word.
    for c in answer.chars().chain(['\n']) {
        if c.is_alphanumeric() {
            word.push(c);
            continue;
        }
        if WORDS.contains(&word.as_str()) {
            shape.push_str(&word);
        } else {
            let signs = word.chars().take(RUN);
            shape.extend(signs.map(|c| if c.is_numeric() { '9' } else { 'a' }));
        }
        word.clear();
        match c {
            '\r' => {}
            '\n' => shape.push('|'),
            ' ' | '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>' | '"' | '\\' | '*' | '+' | '-'
            | '.' | ':' | ',' | '/' | '$' | '%' => shape.push(c),
            _ => shape.push('?'),
        }
        if shape.len() >= LONGEST {
            break;
        }
    }
    shape.chars().take(LONGEST).collect()
}

/// Adds the step to an error that only the log can explain.
pub(super) fn at_step(command: &str, error: NetError) -> NetError {
    match error {
        NetError::Protocol => NetError::Odd(format!("{}: it broke the parser", step(command))),
        NetError::Odd(shape) => NetError::Odd(format!("{}: {shape}", step(command))),
        other => other,
    }
}

/// The command without the names and numbers in it.
fn step(command: &str) -> &'static str {
    let is = |start: &str| command.starts_with(start);
    match command {
        _ if is("UID FETCH") && command.contains("HEADER.FIELDS") => "headers",
        _ if is("UID FETCH") && command.contains("BODY.PEEK[]") => "a message",
        _ if is("UID FETCH") => "flags",
        _ if is("UID SEARCH") => "search",
        _ if is("SELECT") => "open a folder",
        _ if is("LIST") => "folders",
        _ if is("CAPABILITY") => "abilities",
        _ => "another command",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shape_tells_nothing_about_the_mail() {
        let answer = "* 12 FETCH (UID 4711 FLAGS (\\Seen $Junk) BODY[HEADER.FIELDS (\"FROM\")]<0> {33}\r\n\
            From: Mia Berger <mia@example.com>\r\nSubject: Grüße 42\r\n)\r\n";
        let error = format!("Error(..) during parsing of {answer:?}");
        assert_eq!(
            of_refused(&error),
            "* 99 FETCH (UID 999 FLAGS (\\Seen $aaa) BODY[HEADER.FIELDS (\"aaa\")]<9> {99}|\
             aaa: aaa aaa <aaa?aaa.aaa>|aaa: aaa 99|)|\"|"
        );
        assert_eq!(of_refused("something else"), "no answer");
        assert!(
            of_refused(&format!("x during parsing of {:?}", "a ".repeat(9_000))).len() <= LONGEST
        );
    }
}
