/// Folder names travel in "modified UTF-7": `B&APw-cher` is "Bücher". What does
/// not fit is returned as it is, because it is only for display.
pub(super) fn decode(name: &str) -> String {
    let mut text = String::new();
    let mut rest = name;
    while let Some((before, after)) = rest.split_once('&') {
        text.push_str(before);
        let Some((coded, after)) = after.split_once('-') else {
            return name.to_owned();
        };
        if coded.is_empty() {
            text.push('&');
        } else if let Some(part) = decode_part(coded) {
            text.push_str(&part);
        } else {
            return name.to_owned();
        }
        rest = after;
    }
    text.push_str(rest);
    text
}

/// The other way round, for a name that goes to the server.
pub(super) fn encode(name: &str) -> String {
    let mut coded = String::new();
    let mut units = Vec::new();
    for c in name.chars() {
        if matches!(c, ' '..='~') {
            encode_part(&mut coded, &mut units);
            coded.push(c);
            if c == '&' {
                coded.push('-');
            }
        } else {
            units.extend_from_slice(c.encode_utf16(&mut [0; 2]));
        }
    }
    encode_part(&mut coded, &mut units);
    coded
}

fn encode_part(coded: &mut String, units: &mut Vec<u16>) {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";
    if units.is_empty() {
        return;
    }
    let digit = |six: u32| DIGITS.get((six & 63) as usize).copied().map(char::from);
    coded.push('&');
    let (mut bits, mut count) = (0_u32, 0);
    for unit in units.drain(..) {
        bits = (bits & 0x3f) << 16 | u32::from(unit);
        count += 16;
        while count >= 6 {
            count -= 6;
            coded.extend(digit(bits >> count));
        }
    }
    if count > 0 {
        coded.extend(digit(bits << (6 - count)));
    }
    coded.push('-');
}

/// Base64 with `,` for `/`, without padding, over UTF-16.
fn decode_part(coded: &str) -> Option<String> {
    let mut units = Vec::new();
    let (mut bits, mut count) = (0_u32, 0);
    for c in coded.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b',' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(value);
        count += 6;
        if count >= 16 {
            count -= 16;
            units.push((bits >> count) as u16);
            bits &= (1 << count) - 1;
        }
    }
    // Only the padding of the final six-bit group may be left. Do not
    // silently remove a broken part from a displayed folder name.
    if units.is_empty() || count >= 6 || bits != 0 {
        return None;
    }
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_with_other_letters_are_readable() {
        assert_eq!(decode("INBOX"), "INBOX");
        assert_eq!(decode("Entw&APw-rfe"), "Entwürfe");
        assert_eq!(decode("&U,BTFw-"), "台北");
        assert_eq!(decode("&2D3eAA-"), "\u{1F600}");
        assert_eq!(decode("Q&-A"), "Q&A");
    }

    #[test]
    fn what_is_encoded_reads_the_same() {
        for name in [
            "INBOX",
            "Entwürfe",
            "台北",
            "\u{1F600}",
            "Q&A",
            "Bücher / 2026 ü",
        ] {
            assert_eq!(decode(&encode(name)), name);
        }
        assert_eq!(encode("Entwürfe"), "Entw&APw-rfe");
        assert_eq!(encode("台北"), "&U,BTFw-");
    }

    #[test]
    fn broken_names_stay_as_they_are() {
        for name in [
            "a&b",
            "a&!!-",
            "&2D0-",
            "Bücher & Co",
            "a&A-b",
            "&APx-",
            "&APwA-",
        ] {
            assert_eq!(decode(name), name);
        }
    }
}
