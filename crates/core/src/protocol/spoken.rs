//! What an AI made of a spoken mail.

use serde::Deserialize;

/// The answer to `Question::Voice`. Nothing in it is sent: it fills a mail that
/// the user looks at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Spoken {
    /// The open mail is answered.
    pub reply: bool,
    /// As the user named them: a name, a role or an address.
    pub to: Vec<String>,
    pub subject: String,
    pub text: String,
}

/// More people than anybody names in one breath.
const MOST_PEOPLE: usize = 10;

impl Spoken {
    /// Reads the object in an answer, also if the AI put words or a fence
    /// around it. `None` if there is none with a text.
    pub fn read(answer: &str) -> Option<Self> {
        let from = answer.find('{')?;
        let to = answer.rfind('}')?;
        let object = answer.get(from..=to)?;
        let mut read: Self = serde_json::from_str(object).ok()?;
        read.to.retain(|person| !person.trim().is_empty());
        read.to.truncate(MOST_PEOPLE);
        (!read.text.trim().is_empty()).then_some(read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_object_is_found_and_the_rest_is_not() {
        let answer = "Here it is:\n```json\n{\"to\": [\"Mia\", \" \"], \"text\": \"Hi\"}\n```";
        let read = Spoken::read(answer).unwrap();
        assert_eq!(
            (read.to, read.text.as_str()),
            (vec!["Mia".to_owned()], "Hi")
        );
        assert!(!read.reply && read.subject.is_empty());
    }

    #[test]
    fn a_broken_answer_is_not_a_mail() {
        for answer in [
            "",
            "Hi Mia",
            "}{",
            "{\"text\": 4}",
            "{\"text\": \"  \"}",
            "{\"to\": \"Mia\", \"text\": \"Hi\"}",
        ] {
            assert_eq!(Spoken::read(answer), None, "{answer}");
        }
    }
}
