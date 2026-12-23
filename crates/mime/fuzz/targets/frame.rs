#![no_main]

use barre_worker::{LARGEST_FRAME, LARGEST_MESSAGE, Request, Response, read};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|content: &[u8]| {
    let Ok(length) = u32::try_from(content.len()) else {
        return;
    };
    let frame = [&length.to_le_bytes(), content].concat();
    let _ = read::<Response>(&mut &*frame, LARGEST_MESSAGE);
    let _ = read::<Request>(&mut &*frame, LARGEST_FRAME);
});
