//! Answers that would not go to the sender.

use barre_core::mime::Headers;

/// Where an answer would go, if that is at another domain than the sender's.
/// Lists and newsletters do that on purpose, so they are not named.
pub fn replies_elsewhere(headers: &Headers) -> Option<&str> {
    let domain = |email: &str| Some(email.split_once('@')?.1.to_lowercase());
    let sender = domain(&headers.from.first()?.email)?;
    let reply = &headers.reply_to.first()?.email;
    let other = domain(reply)?;
    let within = |one: &str, all: &str| one == all || one.ends_with(&format!(".{all}"));
    let related = within(&sender, &other) || within(&other, &sender);
    (!related && headers.unsubscribe.is_none()).then_some(reply)
}

#[cfg(test)]
mod tests {
    use barre_core::mime::{Address, Unsubscribe};

    use super::*;

    #[test]
    fn an_answer_that_would_go_elsewhere_is_named() {
        let address = |email: &str| Address {
            name: None,
            email: email.into(),
        };
        let mut headers = Headers {
            from: vec![address("a@bank.example")],
            ..Headers::default()
        };
        assert_eq!(replies_elsewhere(&headers), None);
        for same in ["b@bank.example", "b@mail.bank.example"] {
            headers.reply_to = vec![address(same)];
            assert_eq!(replies_elsewhere(&headers), None);
        }
        headers.reply_to = vec![address("x@evilbank.example")];
        assert_eq!(replies_elsewhere(&headers), Some("x@evilbank.example"));
        headers.unsubscribe = Some(Unsubscribe::Page(String::new()));
        assert_eq!(replies_elsewhere(&headers), None);
    }
}
