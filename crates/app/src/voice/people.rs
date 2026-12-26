//! Who a spoken name means. Only a clear case goes into the mail by itself.

use barre_core::mime::Address;

use crate::composer::is_address;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Judged {
    Take(Address),
    /// The user says which one, or confirms an address that was only heard.
    Choose(Vec<Address>),
    Nobody,
}

/// `found` is what the mail on this computer knows for `name`.
pub fn judge(name: &str, found: &[Address]) -> Judged {
    let name = name.trim();
    if is_address(name) {
        let known = found
            .iter()
            .find(|one| one.email.eq_ignore_ascii_case(name));
        return match known {
            Some(one) => Judged::Take(one.clone()),
            // A letter heard wrong would send the mail to a stranger.
            None => {
                let heard = Address {
                    name: None,
                    email: name.to_lowercase(),
                };
                Judged::Choose(found.iter().cloned().chain([heard]).collect())
            }
        };
    }
    match found {
        [] => Judged::Nobody,
        [one] => Judged::Take(one.clone()),
        several => Judged::Choose(several.to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(email: &str) -> Address {
        Address {
            name: None,
            email: email.into(),
        }
    }

    #[test]
    fn one_known_person_is_taken() {
        let mia = person("mia@example.com");
        let found = std::slice::from_ref(&mia);
        assert_eq!(judge("Mia", found), Judged::Take(mia.clone()));
        assert_eq!(judge("MIA@example.com", found), Judged::Take(mia));
    }

    #[test]
    fn doubt_is_left_to_the_user() {
        let both = [person("mia@example.com"), person("mia@example.org")];
        assert_eq!(judge("Mia", &both), Judged::Choose(both.to_vec()));
        assert_eq!(judge("my boss", &[]), Judged::Nobody);
        // Heard, and known to nobody.
        assert_eq!(
            judge("Eve@example.com", &[]),
            Judged::Choose(vec![person("eve@example.com")])
        );
        // Close to a known one, but not it.
        let close = [person("mia@example.com.au")];
        assert!(matches!(judge("mia@example.com", &close), Judged::Choose(all) if all.len() == 2));
    }
}
