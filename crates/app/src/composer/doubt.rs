//! What to ask about before a mail goes out: a missing subject, a file that the
//! text mentions and nobody attached, or many addresses that everyone sees.
use barre_i18n::t;

/// More addresses than this in To and Cc are asked about.
const MANY: usize = 10;

/// The beginnings of words that speak of an attached file.
const MENTIONS: [&str; 9] = [
    "attach",
    "enclosed",
    "anbei",
    "angehäng",
    "angehaeng",
    "beigefüg",
    "beigefueg",
    "beigelegt",
    "anhaeng",
];

/// The question and what it says below. `None` if all looks complete.
/// `seen` is how many addresses the other recipients see.
pub(super) fn question(
    subject: &str,
    text: &str,
    has_files: bool,
    seen: usize,
) -> Option<(&'static str, &'static str)> {
    let forgotten = !has_files && mentions_file(text);
    match (subject.is_empty(), forgotten) {
        (false, false) if seen > MANY => Some((
            t("Send to more than 10 people?"),
            t("They all see each other's addresses. Bcc hides them."),
        )),
        (false, false) => None,
        (true, false) => Some((t("Send without a subject?"), "")),
        (false, true) => Some((
            t("Send without an attachment?"),
            t("Your text mentions one."),
        )),
        (true, true) => Some((
            t("Send without subject and attachment?"),
            t("Your text mentions an attachment."),
        )),
    }
}

/// English and German. Quoted and forwarded text is someone else's and does not
/// count.
fn mentions_file(text: &str) -> bool {
    let own = text
        .lines()
        .take_while(|line| line.trim() != "Forwarded message")
        .filter(|line| !line.trim_start().starts_with('>'));
    own.flat_map(|line| line.split(['.', '!', '?']))
        .any(|sentence| {
            let lower = sentence.to_lowercase();
            let words: Vec<_> = lower
                .split(|c: char| !c.is_alphanumeric())
                .filter(|word| !word.is_empty())
                .collect();
            let named = words.iter().any(|word| {
                // "Anhänger" is a trailer or a follower.
                let german = word.ends_with("anhang")
                    || (word.contains("anhäng") && !word.contains("anhänger"));
                german || MENTIONS.iter().any(|start| word.starts_with(start))
            });
            // "Ich hänge die Rechnung an."
            let split = words.last() == Some(&"an")
                && words.iter().any(|word| matches!(*word, "hänge" | "haenge"));
            named || split
        })
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use gpui_base::actions::{Cancel, Confirm};

    use super::*;
    use crate::composer::Phase;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[test]
    fn a_mentioned_file_is_noticed_in_both_languages() {
        for text in [
            "Please find attached the invoice.",
            "I'm attaching it",
            "See the attachment!",
            "The form is enclosed.",
            "Anbei die Rechnung",
            "Die Datei ist im Anhang.",
            "Siehe Dateianhang",
            "Ich habe es angehängt",
            "Die Anhänge folgen",
            "Ich hänge dir die Rechnung an.",
            "Beigefügt ist der Plan",
        ] {
            assert!(mentions_file(text), "{text}");
        }
    }

    #[test]
    fn other_words_and_other_peoples_text_do_not_count() {
        for text in [
            "",
            "See you on Monday",
            "Der Anhänger steht vor dem Haus",
            "Ich hänge noch im Büro",
            "Yes\n\nOn Monday, Mia wrote:\n> See attached",
            "FYI\n\nForwarded message\nFrom: Mia\n\nSee attached",
        ] {
            assert!(!mentions_file(text), "{text}");
        }
    }

    #[test]
    fn nothing_is_asked_about_a_complete_mail() {
        assert_eq!(question("Hi", "See attached", true, 1), None);
        assert_eq!(question("Hi", "Hello", false, 10), None);
        let (title, _) = question("", "Hello", false, 1).unwrap();
        assert_eq!(title, "Send without a subject?");
        let (title, _) = question("Hi", "Hello", false, 11).unwrap();
        assert_eq!(title, "Send to more than 10 people?");
    }

    #[gpui::test]
    fn a_mail_without_a_subject_goes_only_after_yes(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        cx.simulate_input("mia@example.com");
        let composer = composer(&shell, cx).unwrap();
        cx.simulate_keystrokes("ctrl-enter");
        cx.run_until_parked();
        cx.dispatch_action(Cancel);
        cx.run_until_parked();
        composer.read_with(cx, |composer, _| assert_eq!(composer.phase, Phase::Writing));
        composer.update(cx, |composer, cx| {
            composer.send(cx);
            composer.send(cx);
        });
        cx.run_until_parked();
        cx.dispatch_action(Confirm { secondary: false });
        cx.run_until_parked();
        composer.read_with(cx, |composer, _| assert_ne!(composer.phase, Phase::Writing));
    }
}
