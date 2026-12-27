//! Makes the PDF of an HTML file, to look at what "Save PDF" would write:
//! `cargo run -p barre-page --example paper -- mail.html out.pdf 720`.

use std::collections::HashMap;
use std::error::Error;
use std::{env, fs};

use barre_mime::{ROOM, sheets};
use barre_page::{Look, Part, draw, pdf};

fn main() -> Result<(), Box<dyn Error>> {
    let given: Vec<String> = env::args().skip(1).collect();
    let [file, out, width] = given.as_slice() else {
        return Err("mail.html out.pdf width".into());
    };
    let html = fs::read_to_string(file)?;
    let look = Look {
        width: width.parse()?,
        scale: 2.5,
        strip_tracking: true,
    };
    let page = draw(&html, HashMap::new(), look)?;
    let pictures = [page.bitmap];
    let across = pictures[0].width;
    let down = (u64::from(across) * u64::from(ROOM.1) / u64::from(ROOM.0)) as u32;
    let cut = sheets(&pictures, across, down);
    let part = Part {
        html,
        pictures: HashMap::new(),
    };
    fs::write(out, pdf(vec![part], look, across, &cut)?)?;
    println!("{} pages", cut.len());
    Ok(())
}
