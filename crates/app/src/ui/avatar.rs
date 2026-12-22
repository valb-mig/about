use std::env;
use std::path::PathBuf;

use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Glyph;
use crate::theme;

const SIZE: Pixels = px(28.);

fn author(avatar: impl IntoElement, name: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(14.))
        .font_semibold()
        .child(avatar)
        .child(name.into())
}

pub fn user() -> Div {
    let name = env::var("USER").unwrap_or_else(|_| "você".to_owned());
    let initial = name.chars().take(1).collect::<String>().to_uppercase();
    let face = face();
    author(
        circle(theme::INK)
            .text_color(rgb(theme::PAPER))
            .when(face.is_none(), |this| this.child(initial))
            .when_some(face, |this, path| {
                this.child(img(path).size(SIZE).rounded_full())
            }),
        name,
    )
}

pub fn claude() -> Div {
    author(
        circle(theme::CLAUDE_SOFT)
            .text_color(rgb(theme::CLAUDE))
            .child(Icon::from(Glyph::Claude).size(px(16.))),
        "Claude",
    )
}

fn circle(color: u32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(SIZE)
        .rounded_full()
        .overflow_hidden()
        .bg(rgb(color))
}

fn face() -> Option<PathBuf> {
    let home = env::home_dir()?;
    [".face", ".face.icon"]
        .map(|name| home.join(name))
        .into_iter()
        .find(|path| path.is_file())
}
