use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use barre_core::faces::site_of;
use gpui::{
    AnimationExt, AnyElement, App, Global, InteractiveElement, IntoElement, ParentElement, Pixels,
    RenderImage, Styled, div, img,
};
use image::Frame;

use super::gradient::{Gradient, gradient};
use crate::motion;
use crate::theme::ActiveLook;

/// Enough for several screens of senders. After that the cache starts over.
const CACHED: usize = 256;

#[derive(Default)]
struct Drawn(HashMap<Gradient, Arc<RenderImage>>);

impl Global for Drawn {}

/// What is known about the pictures of companies.
#[derive(Default)]
pub struct Faces {
    ask: Option<Rc<dyn Fn(String)>>,
    /// `None` while nobody answered, which may be forever.
    known: HashMap<String, Option<Face>>,
}

struct Face {
    picture: Arc<RenderImage>,
    since: Instant,
}

impl Global for Faces {}

impl Faces {
    /// `ask` is called once for each site that comes on screen.
    pub fn begin(ask: Rc<dyn Fn(String)>, cx: &mut App) {
        cx.default_global::<Self>().ask = Some(ask);
    }

    pub fn add(site: String, picture: Arc<RenderImage>, cx: &mut App) {
        let faces = cx.default_global::<Self>();
        // Nobody asked for it, or not any more.
        let Some(known) = faces.known.get_mut(&site) else {
            return cx.drop_image(picture, None);
        };
        let since = known.as_ref().map_or_else(Instant::now, |old| old.since);
        let old = known.replace(Face { picture, since });
        if let Some(old) = old {
            cx.drop_image(old.picture, None);
        }
    }

    /// Everything is asked again when it comes on screen.
    pub fn forget(cx: &mut App) {
        let known = std::mem::take(&mut cx.default_global::<Self>().known);
        // The graphics memory is not freed with the last reference.
        for face in known.into_values().flatten() {
            cx.drop_image(face.picture, None);
        }
    }

    fn of(address: &str, cx: &mut App) -> Option<(Arc<RenderImage>, Duration)> {
        let site = site_of(address)?;
        let faces = cx.default_global::<Self>();
        if let Some(known) = faces.known.get(&site) {
            let face = known.as_ref()?;
            return Some((face.picture.clone(), face.since.elapsed()));
        }
        let ask = faces.ask.clone()?;
        if faces.known.len() >= CACHED {
            Self::forget(cx);
        }
        cx.default_global::<Self>().known.insert(site.clone(), None);
        ask(site);
        None
    }
}

/// The round picture of a sender, `size` wide. A company shows its own sign if
/// the sender is `proven`: a forged mail must not look like the real one.
pub fn avatar(address: &str, proven: bool, size: Pixels, cx: &mut App) -> AnyElement {
    let ground = img(drawn(address, cx)).size(size).rounded_full();
    let Some((picture, age)) = proven.then(|| Faces::of(address, cx)).flatten() else {
        return ground.flex_none().into_any_element();
    };
    let ring = cx.look().ink.opacity(0.08);
    let face = div()
        .absolute()
        .inset_0()
        .rounded_full()
        .child(img(picture).size(size).rounded_full())
        // White signs would have no edge on white paper.
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .border_1()
                .border_color(ring),
        );
    if age > motion::OPEN {
        return face.relative().size(size).flex_none().into_any_element();
    }
    let face = face.with_animation("face", motion::fade_in(), |face, part| face.opacity(part));
    div()
        .id("avatar")
        .relative()
        .size(size)
        .flex_none()
        .child(ground)
        .child(face)
        .into_any_element()
}

fn drawn(address: &str, cx: &mut App) -> Arc<RenderImage> {
    let gradient = gradient(address);
    let drawn = cx.default_global::<Drawn>();
    let old = match drawn.0.len() >= CACHED && !drawn.0.contains_key(&gradient) {
        true => std::mem::take(&mut drawn.0),
        false => HashMap::new(),
    };
    let image = drawn.0.entry(gradient).or_insert_with_key(|gradient| {
        Arc::new(RenderImage::new(vec![Frame::new(gradient.draw())]))
    });
    let image = image.clone();
    for image in old.into_values() {
        cx.drop_image(image, None);
    }
    image
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::TestAppContext;
    use image::RgbaImage;

    use super::*;

    fn picture() -> Arc<RenderImage> {
        Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(1, 1))]))
    }

    #[gpui::test]
    fn a_site_is_asked_for_once_until_all_is_forgotten(cx: &mut TestAppContext) {
        let asked = Rc::new(RefCell::new(Vec::new()));
        let ask = asked.clone();
        cx.update(|cx| {
            Faces::begin(Rc::new(move |site| ask.borrow_mut().push(site)), cx);
            for address in ["a@shop.example", "b@mail.shop.example", "mia@gmail.com"] {
                assert!(Faces::of(address, cx).is_none());
            }
            assert_eq!(*asked.borrow(), ["shop.example"]);
            Faces::add("shop.example".into(), picture(), cx);
            Faces::add("other.example".into(), picture(), cx);
            assert!(Faces::of("c@shop.example", cx).is_some());
            assert!(Faces::of("c@other.example", cx).is_none());
            Faces::forget(cx);
            assert!(Faces::of("a@shop.example", cx).is_none());
            assert_eq!(asked.borrow().len(), 3);
        });
    }
}
