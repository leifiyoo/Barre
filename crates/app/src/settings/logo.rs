//! The logo under the signature of an account.

use barre_i18n::{key, t};
use std::io::Read;
use std::path::Path;

use barre_core::mime::{LARGEST_LOGO, logo};
use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, PathPromptOptions, Styled, div,
};
use gpui_component::h_flex;

use super::accounts::AccountForm;
use super::page::row;
use crate::theme::ActiveLook;
use crate::ui::plain_button;

const NO_LOGO: &str = key("Choose a PNG, JPEG or GIF picture of at most 200 KB.");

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
        if picture.is_some() {
            self.logo = picture;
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
                this.logo_error = None;
                this.save(cx);
            }))
        });
        let buttons = h_flex().gap_2().child(choose).children(remove);
        let mut rows = vec![row(t("Signature logo"), buttons, cx).into_any_element()];
        rows.extend(self.logo_error.map(|error| {
            let error = div().pb_2().text_color(cx.look().negative).child(error);
            error.into_any_element()
        }));
        rows
    }
}
