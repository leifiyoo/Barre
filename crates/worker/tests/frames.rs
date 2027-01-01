// The helpers are only used by tests, where a panic is the right answer.
#![allow(clippy::unwrap_used)]

use std::io::Cursor;

use barre_mime::{Address, Bitmap, Block, ImageError, Message, ParseError, ParseOptions, Span};
use barre_worker::{
    FrameError, LARGEST_FRAME, LARGEST_ICONS, LARGEST_MESSAGE, Request, Response, read, serve,
    write,
};

fn frame(value: &impl serde::Serialize) -> Vec<u8> {
    let mut bytes = Vec::new();
    write(&mut bytes, value).unwrap();
    bytes
}

fn answers(requests: &[Request]) -> Vec<Response> {
    let input: Vec<u8> = requests.iter().flat_map(frame).collect();
    let mut output = Vec::new();
    serve(Cursor::new(input), &mut output).unwrap();
    let mut output = Cursor::new(output);
    std::iter::from_fn(|| read(&mut output, LARGEST_FRAME).unwrap()).collect()
}

#[test]
fn every_frame_survives_the_pipe() {
    let requests = [
        Request::Parse {
            raw: vec![0, 255],
            options: ParseOptions {
                trusted_authserv: vec!["mx.example".into()],
                strip_tracking: true,
            },
        },
        Request::Attachment {
            raw: Vec::new(),
            part: 7,
        },
        Request::Image(vec![1; 70_000]),
    ];
    for request in requests {
        let mut pipe = Cursor::new(frame(&request));
        assert_eq!(read(&mut pipe, LARGEST_FRAME).unwrap(), Some(request));
        assert_eq!(read::<Request>(&mut pipe, LARGEST_FRAME).unwrap(), None);
    }
    let message = Message {
        body: vec![Block::Quote(vec![Block::Paragraph(vec![Span::plain("ü")])])],
        ..Message::default()
    };
    let bitmap = Bitmap {
        width: 1,
        height: 1,
        rgba: vec![1, 2, 3, 4],
    };
    for response in [
        Response::Message(Box::new(message)),
        Response::File(vec![9]),
        Response::Bitmap(bitmap),
        Response::ParseFailed(ParseError::Damaged),
        Response::ImageFailed(ImageError::TooLarge),
    ] {
        let mut pipe = Cursor::new(frame(&response));
        assert!(read(&mut pipe, LARGEST_FRAME).unwrap() == Some(response));
    }
}

#[test]
fn the_icon_reply_matches_the_number_the_reader_offers() {
    let icons: Vec<_> = (0..3)
        .map(|id| format!("/{id}{}", "a".repeat(1_998)))
        .collect();
    let reply = Response::Icons(icons.clone());
    assert!(
        matches!(read::<Response>(&mut frame(&reply).as_slice(), LARGEST_ICONS),
        Ok(Some(Response::Icons(found))) if found == icons)
    );
    let mut extra = icons;
    extra.push("/fourth.png".into());
    let bytes = frame(&Response::Icons(extra));
    assert!(matches!(
        read::<Response>(&mut bytes.as_slice(), LARGEST_ICONS),
        Err(FrameError::Damaged)
    ));
}

#[test]
fn missing_pictures_are_bounded_while_reading_a_page() {
    fn page(count: usize) -> Response {
        Response::Page(Box::new(barre_mime::Page {
            bitmap: Bitmap {
                width: 1,
                height: 1,
                rgba: vec![0; 4],
            },
            width: 1.0,
            height: 1.0,
            links: Vec::new(),
            lines: Vec::new(),
            missing: (0..count)
                .map(|id| format!("https://example.test/{id}"))
                .collect(),
        }))
    }
    let accepted = frame(&page(200));
    assert!(matches!(
        read::<Response>(&mut accepted.as_slice(), LARGEST_FRAME),
        Ok(Some(Response::Page(_)))
    ));
    let extra = frame(&page(201));
    assert!(matches!(
        read::<Response>(&mut extra.as_slice(), LARGEST_FRAME),
        Err(FrameError::Damaged)
    ));
}

#[test]
fn a_broken_frame_is_an_error() {
    let whole = frame(&Request::Image(vec![1; 100]));
    for end in [1, 3, 4, 50, whole.len() - 1] {
        let cut = read::<Request>(&mut Cursor::new(&whole[..end]), LARGEST_FRAME);
        assert!(cut.is_err(), "{end}");
    }
    let wrong = [&5_u32.to_le_bytes()[..], &[99; 5]].concat();
    let wrong = read::<Request>(&mut Cursor::new(wrong), LARGEST_FRAME);
    assert!(matches!(wrong, Err(FrameError::Damaged)));
    // Something is left over behind the value.
    let mut long = whole.clone();
    long[..4].copy_from_slice(&(whole.len() as u32 - 3).to_le_bytes());
    long.push(0);
    let long = read::<Request>(&mut Cursor::new(long), LARGEST_FRAME);
    assert!(matches!(long, Err(FrameError::Damaged)));
}

#[test]
fn a_huge_frame_is_refused_before_it_is_read() {
    let huge = Cursor::new(u32::MAX.to_le_bytes());
    let huge = read::<Request>(&mut { huge }, LARGEST_FRAME);
    assert!(matches!(huge, Err(FrameError::TooLarge)));
    let request = Request::Image(vec![0; LARGEST_FRAME]);
    let refused = write(&mut Vec::new(), &request);
    assert!(matches!(refused, Err(FrameError::TooLarge)));
}

/// Barre must survive a worker that was taken over. Reading blocks inside
/// blocks without an end would overflow the stack.
#[test]
fn endless_nesting_is_refused() {
    let message = Response::Message(Box::new(Message {
        body: vec![Block::Quote(vec![Block::Rule])],
        ..Message::default()
    }));
    let bytes = postcard::to_stdvec(&message).unwrap();
    // A quote with one block in it.
    let place = bytes.windows(2).position(|pair| pair == [3, 1]).unwrap();
    let mut evil = bytes[..place].to_vec();
    evil.extend([3, 1].repeat(1_000_000));
    evil.extend(&bytes[place..]);
    let evil = [&(evil.len() as u32).to_le_bytes()[..], &evil].concat();
    let refused = read::<Response>(&mut Cursor::new(evil), LARGEST_MESSAGE);
    assert!(matches!(refused, Err(FrameError::Damaged)));
}

/// A small frame must not become a huge message.
#[test]
fn a_flood_of_empty_parts_is_refused() {
    let many = 1_000_000;
    let floods = [
        vec![Block::Rule; many],
        vec![Block::Paragraph(vec![Span::default(); many])],
        vec![Block::Table(vec![vec![Vec::new(); many]])],
        vec![Block::Table(vec![Vec::new(); many])],
        vec![Block::List {
            ordered: false,
            items: vec![Vec::new(); many],
        }],
    ];
    let mut messages = floods.map(|body| Message {
        body,
        ..Message::default()
    });
    messages[0].body.truncate(10);
    messages[0].headers.to = vec![Address::default(); many];
    for message in messages {
        let bytes = frame(&Response::Message(Box::new(message)));
        let read = read::<Response>(&mut bytes.as_slice(), LARGEST_MESSAGE);
        assert!(matches!(read, Err(FrameError::Damaged)));
    }
    // The count starts again with each message.
    let fine = Response::Message(Box::new(Message {
        body: vec![Block::Rule; 150_000],
        ..Message::default()
    }));
    for _ in 0..3 {
        let bytes = frame(&fine);
        assert!(read::<Response>(&mut bytes.as_slice(), LARGEST_MESSAGE).is_ok());
    }
}

#[test]
fn the_worker_answers_in_order() {
    let raw = b"Subject: Hi\r\nContent-Type: text/plain\r\n\r\nHello".to_vec();
    let found = answers(&[
        Request::Parse {
            raw: raw.clone(),
            options: ParseOptions::default(),
        },
        Request::Attachment { raw, part: 0 },
        Request::Attachment {
            raw: b"Subject: x\r\n\r\n".to_vec(),
            part: 9,
        },
        Request::Image(b"no picture".to_vec()),
        Request::Parse {
            raw: Vec::new(),
            options: ParseOptions::default(),
        },
    ]);
    let [
        Response::Message(message),
        Response::File(file),
        Response::ParseFailed(ParseError::NoSuchPart),
        Response::ImageFailed(ImageError::Unknown),
        Response::ParseFailed(ParseError::Damaged),
    ] = found.as_slice()
    else {
        panic!("wrong answers");
    };
    assert_eq!(message.headers.subject, "Hi");
    assert_eq!(file, b"Hello");
}

#[test]
fn the_deepest_mail_fits_through_the_pipe() {
    let deep = "<blockquote><ul><li><table><tr><th>x".repeat(2_000);
    let raw = format!("Content-Type: text/html\r\n\r\n{deep}").into_bytes();
    let options = ParseOptions::default();
    let found = answers(&[Request::Parse { raw, options }]);
    assert!(matches!(found.as_slice(), [Response::Message(_)]));
}
