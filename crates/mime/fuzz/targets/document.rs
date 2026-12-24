#![no_main]

use barre_page::{Look, document};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let look = Look {
        width: 300.0,
        scale: 1.0,
        strip_tracking: false,
    };
    for file in [bytes.to_vec(), [b"%PDF-1.7\n", bytes].concat()] {
        if let Ok(sheet) = document(file, 0, look) {
            let pixels = sheet.bitmap.width as usize * sheet.bitmap.height as usize;
            assert_eq!(sheet.bitmap.rgba.len(), pixels * 4);
        }
    }
});
