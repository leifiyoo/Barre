//! Draws an HTML file into a PNG, to look at what the reader would show:
//! `cargo run -p barre-page --example draw -- mail.html out.png 680 1.5 [folder]`.
//! Pictures of the mail are taken from the folder, by the last part of their
//! address.

use std::collections::HashMap;
use std::error::Error;
use std::time::Instant;
use std::{env, fs};

use barre_mime::{ParseOptions, parse};
use barre_page::{Look, draw};

fn main() -> Result<(), Box<dyn Error>> {
    let given: Vec<String> = env::args().skip(1).collect();
    let [file, out, width, scale, folder @ ..] = given.as_slice() else {
        return Err("mail.html out.png width scale [folder]".into());
    };
    let html = fs::read_to_string(file)?;
    let mail = format!("Content-Type: text/html; charset=utf-8\r\n\r\n{html}");
    let page = parse(mail.as_bytes(), &ParseOptions::default())?.page;
    let page = page.ok_or("This mail is not designed, so it is shown as text.")?;
    let look = Look {
        width: width.parse()?,
        scale: scale.parse()?,
        strip_tracking: true,
    };
    let start = Instant::now();
    let mut drawn = draw(&page, HashMap::new(), look)?;
    if let [folder] = folder {
        let files = drawn.missing.iter().filter_map(|url| {
            let name = url.rsplit('/').next()?;
            Some((url.clone(), fs::read(format!("{folder}/{name}")).ok()?))
        });
        let files = files.collect();
        drawn = draw(&page, files, look)?;
    }
    let took = start.elapsed();
    let bitmap = &drawn.bitmap;
    let kind = image::ColorType::Rgba8;
    image::save_buffer(out, &bitmap.rgba, bitmap.width, bitmap.height, kind)?;
    println!(
        "{took:?}, {} x {}, missing {:?}",
        drawn.width, drawn.height, drawn.missing
    );
    for one in &drawn.links {
        println!("{one:?}");
    }
    Ok(())
}
