//! The logo under the signature of an account.

use barre_i18n::{key, t};
use std::io::Read;
use std::path::Path;

use std::sync::Arc;

use barre_core::mime::{LARGEST_LOGO, logo};
use gpui::{
    AnyElement, AppContext, Context, Entity, Image, ImageFormat, IntoElement, ParentElement,
    PathPromptOptions, Styled, Subscription, div, img, px,
};
use gpui_component::h_flex;
use gpui_component::slider::{Slider, SliderEvent, SliderState};

use super::accounts::AccountForm;
use super::page::row;
use crate::theme::ActiveLook;
use crate::ui::plain_button;

const NO_LOGO: &str = key("Choose a PNG, JPEG or GIF picture of at most 200 KB.");

/// A picture with more pixels is not shown here, because it takes too much
/// memory to draw. It still goes out with the mail.
const LARGEST_SHOWN: u64 = 4_000_000;

/// The width of the logo, as the user drags it, and the logo at that width.
pub struct LogoSize {
    /// `None` until the user moves the slider.
    pub chosen: Option<u32>,
    shown: u32,
    preview: Option<Arc<Image>>,
    slider: Entity<SliderState>,
    _moved: Subscription,
}

impl LogoSize {
    /// `None` if `picture` is no logo.
    pub fn new(picture: &[u8], chosen: Option<u32>, cx: &mut Context<AccountForm>) -> Option<Self> {
        let read = logo(picture)?;
        let (least, most) = read.widths();
        let shown = read.width_for(chosen);
        let slider = cx.new(|_| {
            SliderState::new()
                .min(least as f32)
                .max(most as f32)
                .default_value(shown as f32)
        });
        let moved = cx.subscribe(&slider, |this, _, event, cx| {
            let (value, let_go) = match event {
                SliderEvent::Change(value) => (value, false),
                SliderEvent::Release(value) => (value, true),
            };
            if let Some(size) = &mut this.logo_size {
                size.shown = value.start().round() as u32;
                size.chosen = Some(size.shown);
            }
            match let_go {
                true => this.save(cx),
                false => cx.notify(),
            }
        });
        let format = match read.file.mime.as_str() {
            "image/png" => ImageFormat::Png,
            "image/jpeg" => ImageFormat::Jpeg,
            _ => ImageFormat::Gif,
        };
        let pixels = u64::from(read.natural.0) * u64::from(read.natural.1);
        Some(Self {
            chosen,
            shown,
            preview: (pixels <= LARGEST_SHOWN)
                .then(|| Arc::new(Image::from_bytes(format, read.file.bytes))),
            slider,
            _moved: moved,
        })
    }
}

/// The picture of the file, or `None` if it can not be a logo.
fn read(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    // One more than allowed tells that the file is too large.
    let most = u64::try_from(LARGEST_LOGO).ok()? + 1;
    let file = std::fs::File::open(path).ok()?;
    file.take(most).read_to_end(&mut bytes).ok()?;
    logo(&bytes).map(|logo| logo.file.bytes)
}

impl AccountForm {
    fn choose_logo(&mut self, cx: &mut Context<Self>) {
        if self.choosing.is_some() {
            return;
        }
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t("Use").into()),
        });
        self.choosing = Some(cx.spawn(async move |this, cx| {
            let chosen = choice.await;
            let path = match chosen {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                _ => None,
            };
            let picture = match path {
                Some(path) => {
                    let picture = cx.background_spawn(async move { read(&path) });
                    Some(picture.await)
                }
                None => None,
            };
            // Fails only when the page is gone.
            let _ = this.update(cx, |this, cx| {
                this.choosing = None;
                if let Some(picture) = picture {
                    this.set_logo(picture, cx);
                }
            });
        }));
    }

    /// `None` is a file that can not be used.
    fn set_logo(&mut self, picture: Option<Vec<u8>>, cx: &mut Context<Self>) {
        self.logo_error = picture.is_none().then_some(t(NO_LOGO));
        if let Some(picture) = picture {
            // Another picture starts at its own usual width.
            self.logo_size = LogoSize::new(&picture, None, cx);
            self.logo = Some(picture);
            self.save(cx);
        }
        cx.notify();
    }

    pub(super) fn logo_rows(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let title = if self.logo.is_some() {
            t("Change")
        } else {
            t("Choose…")
        };
        let choose = plain_button("choose-logo", title)
            .on_click(cx.listener(|this, _, _, cx| this.choose_logo(cx)));
        let remove = self.logo.is_some().then(|| {
            plain_button("remove-logo", t("Remove")).on_click(cx.listener(|this, _, _, cx| {
                this.logo = None;
                this.logo_size = None;
                this.logo_error = None;
                this.save(cx);
            }))
        });
        let buttons = h_flex().gap_2().child(choose).children(remove);
        let mut rows = vec![row(t("Signature logo"), buttons, cx).into_any_element()];
        if let Some(size) = &self.logo_size {
            let slider = Slider::new(&size.slider).accessibility_label(t("Logo size"));
            let slider = div().w(cx.look().size(200.0)).child(slider);
            rows.push(row(t("Logo size"), slider, cx).into_any_element());
            // The height follows the width, so the shape stays.
            rows.extend(size.preview.clone().map(|picture| {
                let picture = img(picture).w(px(size.shown as f32)).max_w_full();
                div().py_3().child(picture).into_any_element()
            }));
        }
        rows.extend(self.logo_error.map(|error| {
            let error = div().pb_2().text_color(cx.look().negative).child(error);
            error.into_any_element()
        }));
        rows
    }
}
