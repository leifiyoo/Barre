#![no_main]

use std::collections::HashMap;

use barre_mime::{ParseOptions, parse};
use barre_page::{Look, draw};
use libfuzzer_sys::fuzz_target;

// The page takes the way of a real mail: first the sanitizer, then the renderer.
fuzz_target!(|html: &str| {
    let mail = format!("Content-Type: text/html; charset=utf-8\r\n\r\n{html}");
    let Ok(message) = parse(mail.as_bytes(), &ParseOptions::default()) else {
        return;
    };
    let Some(page) = message.page else {
        return;
    };
    let look = Look {
        width: 300.0,
        scale: 1.0,
        strip_tracking: true,
    };
    if let Ok(drawn) = draw(&page, HashMap::new(), look) {
        let pixels = drawn.bitmap.width as usize * drawn.bitmap.height as usize;
        assert_eq!(drawn.bitmap.rgba.len(), pixels * 4);
        // The window cuts the text of a line where its letters say.
        for line in &drawn.lines {
            let mut end = 0;
            for letter in &line.letters {
                end += usize::from(letter.bytes);
                assert!(line.text.is_char_boundary(end));
            }
            assert_eq!(end, line.text.len());
        }
        let places: Vec<_> = drawn.links.iter().flat_map(|link| &link.places).collect();
        assert!(places.len() <= 2_000);
        for place in places {
            let sides = [place.x, place.y, place.width, place.height];
            assert!(sides.iter().all(|side| side.is_finite()));
        }
    }
});
