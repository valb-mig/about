use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::*;

use super::Glyph;
use crate::theme;

const SIDE: Rems = theme::size(20.);
const INNER: Rems = theme::size(18.);

#[derive(Clone, Copy)]
pub enum Key {
    Ctrl,
    Shift,
    Esc,
    Enter,
    Left,
    Right,
    Letter(&'static str),
}

pub fn keys(keys: &[Key]) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(3.))
        .text_color(rgb(theme::FADED))
        .children(keys.iter().copied().map(cap))
}

fn cap(key: Key) -> Div {
    let cap = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(SIDE)
        .min_w(SIDE)
        .px(px(5.))
        .rounded(px(5.))
        .border_1()
        .border_b_2()
        .border_color(rgb(theme::LINE))
        .bg(rgb(theme::HOVER_SOFT))
        .text_size(theme::size(11.))
        .line_height(theme::size(11.))
        .font_medium();
    match key {
        Key::Ctrl => cap.child("Ctrl"),
        Key::Shift => cap.child("Shift"),
        Key::Esc => cap.child("Esc"),
        Key::Left => cap.child("←"),
        Key::Right => cap.child("→"),
        Key::Enter => cap.child(Icon::from(Glyph::Enter).size(theme::size(12.))),
        Key::Letter(letter) => cap.child(letter),
    }
}

pub fn keyed(button: Button, shortcut: &[Key]) -> Button {
    let caps = shortcut.iter().copied().map(|key| {
        cap(key)
            .h(INNER)
            .min_w(INNER)
            .border_b_1()
            .border_color(rgba(theme::KEY_LINE))
            .bg(rgba(theme::KEY))
    });
    button.pr(px(6.)).child(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(3.))
            .children(caps),
    )
}

pub fn hinted(
    id: &'static str,
    button: Button,
    text: &'static str,
    shortcut: &'static [Key],
) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .tooltip(hint(text, shortcut))
        .child(button.accessibility_label(text))
}

pub fn hint(
    text: &'static str,
    shortcut: &'static [Key],
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        Tooltip::element(move |_, _| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .py(px(2.))
                .child(text)
                .child(keys(shortcut))
        })
        .build(window, cx)
    }
}
