use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::*;

use super::Glyph;
use crate::theme;

const SIDE: Rems = theme::size(20.);

#[derive(Clone, Copy)]
pub enum Key {
    Ctrl,
    Enter,
    Letter(&'static str),
}

pub fn keys(keys: &[Key]) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(3.))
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
        .font_medium()
        .text_color(rgb(theme::FADED));
    match key {
        Key::Ctrl => cap.child("Ctrl"),
        Key::Enter => cap.child(Icon::from(Glyph::Enter).size(theme::size(12.))),
        Key::Letter(letter) => cap.child(letter),
    }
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
