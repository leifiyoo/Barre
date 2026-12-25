#![no_main]

use barre_mime::{HtmlOptions, site_icons, to_blocks};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|html: &str| {
    let options = HtmlOptions {
        strip_tracking: true,
        ..HtmlOptions::default()
    };
    to_blocks(html, &options);
    // Also read from strangers: the start page of the site of a sender.
    assert!(site_icons(html.as_bytes()).len() <= 3);
});
