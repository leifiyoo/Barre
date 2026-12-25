#![no_main]

use barre_mime::{FACE, decode_face, decode_image};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(bitmap) = decode_image(bytes) {
        let pixels = bitmap.width as usize * bitmap.height as usize;
        assert_eq!(bitmap.rgba.len(), pixels * 4);
    }
    // The icon of a site is as foreign as a picture in a mail.
    if let Ok(face) = decode_face(bytes) {
        assert_eq!(face.rgba.len(), (FACE * FACE * 4) as usize);
    }
});
