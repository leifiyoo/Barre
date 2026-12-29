//! The small picture beside a question: what the answer under the pointer would do.
//! Drawn from shapes, so that it says the same in every language.

use barre_i18n::t;

use gpui::prelude::FluentBuilder;
use gpui::{App, Div, IntoElement, ParentElement, Styled, div, px, rgb};
use gpui_component::{Icon, h_flex, v_flex};

use super::Question;
use crate::theme::{ActiveLook, IconName, fonts};
use crate::welcome::{NIGHT, PAPER};

/// Blue of the envelope in the opening.
const BLUE: u32 = 0x2F6BFF;
const PALE: u32 = 0x9CC4FF;
const WARM: u32 = 0xFF6B40;

pub fn picture(question: Question, yes: bool, addresses: &[String], cx: &App) -> Div {
    let look = *cx.look();
    let inside: Vec<gpui::AnyElement> = match question {
        Question::Accounts => accounts(yes, addresses),
        Question::Lock => lock(yes),
        Question::Autostart => taskbar(yes),
        Question::Images => mail(yes),
        Question::MailApp => link(yes),
        Question::Statistics => numbers(yes),
        Question::Done => Vec::new(),
    };
    v_flex()
        .flex_none()
        .w(look.size(340.0))
        .h(look.size(280.0))
        .p(px(24.0))
        .gap_3()
        .justify_center()
        .rounded(px(28.0))
        .bg(rgb(PAPER))
        .text_color(rgb(NIGHT))
        .font_family(fonts::FAMILY)
        .text_size(look.text())
        .shadow(look.lift())
        .children(inside)
}

/// A line of text that nobody has to read.
fn bar(width: f32, strong: bool) -> Div {
    div()
        .h(px(10.0))
        .w(px(width))
        .rounded_full()
        .bg(rgb(NIGHT))
        .opacity(if strong { 0.55 } else { 0.14 })
}

fn dot(color: u32) -> Div {
    div()
        .size(px(34.0))
        .flex_none()
        .rounded_full()
        .bg(rgb(color))
}

/// A mail in a list.
fn row(color: u32, sender: f32) -> gpui::AnyElement {
    h_flex()
        .gap_3()
        .child(dot(color))
        .child(
            v_flex()
                .gap_2()
                .child(bar(sender, true))
                .child(bar(200.0, false)),
        )
        .into_any_element()
}

fn mark(size: f32) -> Div {
    div()
        .size(px(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(size * 0.28))
        .bg(rgb(BLUE))
        .child(
            Icon::new(IconName::Mark)
                .size(px(size * 0.66))
                .text_color(rgb(PAPER)),
        )
}

fn accounts(yes: bool, addresses: &[String]) -> Vec<gpui::AnyElement> {
    let colors = [BLUE, WARM, PALE];
    // The last ones, so that the one just added is seen.
    let from = addresses.len().saturating_sub(3);
    let mut rows: Vec<gpui::AnyElement> = addresses
        .iter()
        .skip(from)
        .zip(colors.into_iter().cycle())
        .map(|(address, color)| {
            h_flex()
                .gap_3()
                .child(dot(color))
                .child(div().min_w_0().truncate().child(address.clone()))
                .into_any_element()
        })
        .collect();
    rows.push(
        h_flex()
            .gap_3()
            .opacity(if yes { 1.0 } else { 0.0 })
            .child(
                dot(PAPER)
                    .border_2()
                    .border_dashed()
                    .border_color(rgb(BLUE)),
            )
            .child(bar(150.0, false))
            .into_any_element(),
    );
    rows
}

fn lock(yes: bool) -> Vec<gpui::AnyElement> {
    if !yes {
        return vec![row(BLUE, 90.0), row(WARM, 120.0), row(PALE, 70.0)];
    }
    let dots = (0..8).map(|_| div().size(px(9.0)).rounded_full().bg(rgb(NIGHT)));
    vec![
        v_flex()
            .items_center()
            .gap_5()
            .child(
                div()
                    .size(px(72.0))
                    .rounded_full()
                    .bg(rgb(BLUE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        Icon::new(IconName::Lock)
                            .size(px(32.0))
                            .text_color(rgb(PAPER)),
                    ),
            )
            .child(h_flex().gap_2().children(dots))
            .into_any_element(),
    ]
}

/// The foot of a screen: with Barre in it after a yes.
fn taskbar(yes: bool) -> Vec<gpui::AnyElement> {
    let app = |color: u32| {
        div()
            .size(px(34.0))
            .rounded(px(9.0))
            .bg(rgb(color))
            .opacity(0.35)
    };
    let bar = h_flex()
        .justify_center()
        .gap_3()
        .p_3()
        .rounded(px(18.0))
        .bg(rgb(0xE9E6F0))
        .child(app(NIGHT))
        .child(app(WARM))
        .map(|bar| match yes {
            true => bar.child(mark(34.0)),
            false => bar.child(app(NIGHT).opacity(0.12)),
        });
    let badge = h_flex()
        .justify_end()
        .opacity(if yes { 1.0 } else { 0.0 })
        .child(
            h_flex()
                .gap_3()
                .p_3()
                .rounded(px(16.0))
                .bg(rgb(0xFFFFFF))
                .child(dot(PALE))
                .child(
                    v_flex()
                        .gap_2()
                        .child(self::bar(70.0, true))
                        .child(self::bar(120.0, false)),
                ),
        );
    vec![badge.into_any_element(), bar.into_any_element()]
}

/// A newsletter: with its picture, or with the place for it.
fn mail(yes: bool) -> Vec<gpui::AnyElement> {
    let picture = div().h(px(120.0)).w_full().rounded(px(14.0));
    let picture = match yes {
        true => picture
            .bg(rgb(PALE))
            .flex()
            .items_end()
            .justify_end()
            .p_3()
            .child(div().size(px(56.0)).rounded_full().bg(rgb(WARM))),
        false => picture
            .border_2()
            .border_dashed()
            .border_color(rgb(NIGHT).opacity(0.25))
            .flex()
            .items_center()
            .justify_center()
            .child(div().opacity(0.6).child(t("Load images"))),
    };
    vec![
        row(BLUE, 100.0),
        picture.into_any_element(),
        bar(260.0, false).into_any_element(),
    ]
}

/// An address on a web page, and where the click on it goes.
fn link(yes: bool) -> Vec<gpui::AnyElement> {
    vec![
        v_flex()
            .items_center()
            .gap_4()
            .child(
                div()
                    .text_color(rgb(BLUE))
                    .underline()
                    .child("mia@example.com"),
            )
            .child(Icon::new(IconName::CaretDown).size(px(24.0)))
            .child(match yes {
                true => mark(72.0),
                false => div()
                    .size(px(72.0))
                    .rounded(px(20.0))
                    .bg(rgb(NIGHT))
                    .opacity(0.12),
            })
            .into_any_element(),
    ]
}

/// The few things that would be sent, or nothing.
fn numbers(yes: bool) -> Vec<gpui::AnyElement> {
    let line = |width: f32| {
        h_flex()
            .gap_3()
            .child(
                Icon::new(if yes {
                    IconName::Check
                } else {
                    IconName::Close
                })
                .size(px(18.0))
                .text_color(rgb(if yes { BLUE } else { NIGHT })),
            )
            .child(bar(width, yes))
            .into_any_element()
    };
    vec![line(70.0), line(120.0), line(90.0), line(50.0)]
}
