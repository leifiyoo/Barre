//! What a mail says that is new. The list and notifications show how a mail
//! starts, and the mail that it answers must not show there.

/// `text` without quoted lines, the lines that announce them and whatever
/// follows the head of a forwarded or answered mail. In any language, so it goes
/// by the shape and not by words. All of `text` if nothing else would be left.
pub fn new_text(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut quoting = false;
    for (at, line) in lines.iter().enumerate() {
        if divides(line) || starts_head(lines.get(at..).unwrap_or_default()) {
            break;
        }
        let quoted = line.starts_with('>');
        if quoted && !quoting {
            drop_announcement(&mut kept);
        }
        // Blank lines within a quote do not end it.
        quoting = quoted || (quoting && line.is_empty());
        if !quoted {
            kept.push(line);
        }
    }
    let new = kept.join("\n");
    match new.trim().is_empty() {
        true => text.to_owned(),
        false => new.trim().to_owned(),
    }
}

/// A line such as `-----Original Message-----`, or the long one that Outlook
/// draws.
fn divides(line: &str) -> bool {
    let named = line.starts_with("-----") && line.ends_with("-----");
    let drawn = line.len() >= 20 && line.bytes().all(|byte| byte == b'_');
    drawn || (named && line.chars().any(char::is_alphabetic))
}

/// Three lines with a name and a value, one of them with an address: the head
/// that some programs put before the mail that is answered.
fn starts_head(lines: &[&str]) -> bool {
    let named = |line: &&&str| {
        let name = line.split_once([':', '：']).map(|(name, _)| name);
        // French writes a space before the colon.
        name.is_some_and(|name| {
            let name = name.trim_end();
            !name.is_empty() && name.chars().count() <= 20 && name.split(' ').count() <= 3
        })
    };
    let head: Vec<&&str> = lines.iter().take_while(named).take(5).collect();
    head.len() >= 3 && head.iter().any(|line| line.contains('@'))
}

/// Takes "On Monday, Mia wrote:" off the end. It ends in a colon and names a
/// day or an address, and some programs break it into two lines.
fn drop_announcement(kept: &mut Vec<&str>) {
    let blank = kept.iter().rev().take_while(|line| line.is_empty()).count();
    let end = kept.len() - blank;
    let names = |line: &str| line.chars().any(|one| one.is_numeric() || one == '@');
    let line = |back: usize| end.checked_sub(back).and_then(|at| kept.get(at)).copied();
    let Some(last) = line(1).filter(|line| line.ends_with([':', '：'])) else {
        return;
    };
    let first = line(2).filter(|line| !line.is_empty() && names(line));
    let take = match (names(last), first) {
        (true, _) => 1,
        (false, Some(_)) => 2,
        (false, None) => return,
    };
    kept.truncate(end - take);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_new_is_left() {
        for quoted in [
            "Yes\n\nOn Sun, 27 Dec 2026, 17:35, me@example.com wrote:\n> test\n>\n> hi",
            "Yes\nAm 27.12.2026 um 17:35 schrieb Mia <mia@example.com>:\n> test",
            "Yes\n\nLe dim. 27 déc. 2026 à 17:35, Mia <mia@example.com> a\nécrit :\n\n> test",
            "Yes\n\n2026年12月27日(日) 17:35 Mia <mia@example.com>：\n> test",
            "Yes\n\n-----Ursprüngliche Nachricht-----\nVon: Mia\nHallo",
            "Yes\n\n________________________________\nDe: Mia\nHola",
            "Yes\n\nVon: Mia <mia@example.com>\nGesendet: Sonntag\nAn: Ada\nBetreff: Test\n\nHallo",
        ] {
            assert_eq!(new_text(quoted), "Yes", "{quoted}");
        }
    }

    #[test]
    fn answers_between_quoted_lines_stay() {
        let text = "> When?\nAt noon.\n> Where?\nHere.";
        assert_eq!(new_text(text), "At noon.\nHere.");
        // A colon alone announces nothing.
        assert_eq!(new_text("The list:\n> milk"), "The list:");
    }

    #[test]
    fn a_mail_that_is_all_quote_is_shown_as_it_is() {
        for text in [
            "> Only this",
            "---------- Forwarded message ----------\nFrom: a@example.com\nHi",
            "",
        ] {
            assert_eq!(new_text(text), text);
        }
    }
}
