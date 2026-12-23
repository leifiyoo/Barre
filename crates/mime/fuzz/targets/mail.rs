#![no_main]

use barre_mime::{ParseOptions, attachment, parse};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|raw: &[u8]| {
    let options = ParseOptions {
        trusted_authserv: vec!["mx.google.com".into()],
        strip_tracking: true,
    };
    let Ok(message) = parse(raw, &options) else {
        return;
    };
    for file in &message.attachments {
        let _ = attachment(raw, file.part);
    }
});
