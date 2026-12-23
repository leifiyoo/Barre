//! Neither side of the pipe trusts the other.

use barre_mime::{Block, Message, ParseOptions, Span};
use barre_worker::{LARGEST_FRAME, LARGEST_MESSAGE, Request, Response, read};
use proptest::collection::vec;
use proptest::prelude::*;

fn read_both(bytes: &[u8]) {
    let _ = read::<Response>(&mut &*bytes, LARGEST_MESSAGE);
    let _ = read::<Request>(&mut &*bytes, LARGEST_FRAME);
}

/// A frame that says the right length, so that what is in it gets read.
fn framed(content: &[u8]) -> Vec<u8> {
    let length = u32::try_from(content.len()).unwrap_or(u32::MAX);
    [&length.to_le_bytes(), content].concat()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        cases: 2_000,
        ..ProptestConfig::default()
    })]

    #[test]
    fn any_bytes_are_read_or_refused(bytes in vec(any::<u8>(), 0..400)) {
        read_both(&bytes);
        read_both(&framed(&bytes));
        // The first byte says that it is a message.
        read_both(&framed(&[&[0], &*bytes].concat()));
    }

    #[test]
    fn any_change_to_a_real_frame_is_read_or_refused(
        changes in vec((any::<prop::sample::Index>(), any::<u8>()), 1..8),
    ) {
        let text = vec![Span::plain("Hello")];
        let row = vec![vec![Block::Rule], vec![Block::Heading(1, text.clone())]];
        let message = Response::Message(Box::new(Message {
            body: vec![Block::Quote(vec![Block::Paragraph(text)]), Block::Table(vec![row])],
            ..Message::default()
        }));
        let request = Request::Parse { raw: vec![1; 9], options: ParseOptions::default() };
        let frames = [postcard::to_stdvec(&message), postcard::to_stdvec(&request)];
        for mut bytes in frames.into_iter().flatten() {
            for (place, byte) in &changes {
                *place.get_mut(&mut bytes) = *byte;
            }
            read_both(&framed(&bytes));
        }
    }
}
