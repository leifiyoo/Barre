#![no_main]

use barre_mime::decode_image;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    if let Ok(bitmap) = decode_image(bytes) {
        let pixels = bitmap.width as usize * bitmap.height as usize;
        assert_eq!(bitmap.rgba.len(), pixels * 4);
    }
});
