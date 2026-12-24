use std::collections::HashMap;
use std::sync::Mutex;

use barre_mime::picture_for_page;
use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request, Url};

/// Decoded, all pictures of a page together. Each pixel takes four bytes.
const MOST_PIXELS: u64 = 40_000_000;
const MOST_MISSING: usize = 100;

/// All that the renderer can ask for. It hands out the pictures that came with the
/// page. For everything else it only writes down the address.
pub struct Pictures {
    here: HashMap<String, Bytes>,
    refused: Mutex<Vec<String>>,
}

impl Pictures {
    pub fn new(files: HashMap<String, Vec<u8>>) -> Self {
        let mut left = MOST_PIXELS;
        let mut here = HashMap::new();
        for (url, file) in files {
            let url = Url::parse(&url).map_or(url, Into::into);
            // One that nobody can show stays empty, and is not asked for again.
            let file = match picture_for_page(file) {
                Ok((file, pixels)) if pixels <= left => {
                    left -= pixels;
                    file.into()
                }
                _ => Bytes::new(),
            };
            here.insert(url, file);
        }
        Self {
            here,
            refused: Mutex::default(),
        }
    }

    /// The address of a picture, if it lies on a server and was not here.
    pub fn refused(&self, source: &str) -> Option<String> {
        let url: String = Url::parse(source).ok()?.into();
        let refused = self.refused.lock().ok()?;
        refused.contains(&url).then_some(url)
    }

    /// Those that lie on a server and were not here.
    pub fn refused_among(&self, urls: Vec<String>) -> Vec<String> {
        let mut urls = urls;
        match self.refused.lock() {
            Ok(refused) => urls.retain(|url| refused.contains(url)),
            Err(_) => urls.clear(),
        }
        urls
    }
}

impl NetProvider for Pictures {
    fn fetch(&self, _: usize, request: Request, handler: Box<dyn NetHandler>) {
        let on_server = matches!(request.url.scheme(), "https" | "http");
        let url = String::from(request.url);
        match self.here.get(&url) {
            Some(file) if !file.is_empty() => return handler.bytes(url, file.clone()),
            Some(_) => {}
            None if on_server => {
                if let Ok(mut refused) = self.refused.lock()
                    && refused.len() < MOST_MISSING
                    && !refused.contains(&url)
                {
                    refused.push(url.clone());
                }
            }
            None => {}
        }
        handler.error(url, "not here".into());
    }
}
