#![no_main]

use barre_mime::{HtmlOptions, to_blocks};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|html: &str| {
    let options = HtmlOptions {
        strip_tracking: true,
        ..HtmlOptions::default()
    };
    to_blocks(html, &options);
});
