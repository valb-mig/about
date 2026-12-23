use std::env;
use std::path::PathBuf;

use about_core::agent::Face;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;

pub const FACE: f32 = 28.;
const SIZE: Rems = theme::size(FACE);

fn author(avatar: impl IntoElement, name: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_size(theme::size(14.))
        .font_semibold()
        .child(avatar)
        .child(name.into())
}

pub fn user() -> Div {
    author(face(), name())
}

pub fn face() -> Div {
    let photo = photo();
    let initial = name().chars().take(1).collect::<String>().to_uppercase();
    circle(theme::palette().ink)
        .text_color(rgb(theme::palette().paper))
        .shadow(vec![BoxShadow {
            color: rgba(theme::palette().ring).into(),
            offset: Point::default(),
            blur_radius: px(0.),
            spread_radius: px(1.),
            inset: false,
        }])
        .when(photo.is_none(), |this| this.child(initial))
        .when_some(photo, |this, path| {
            this.child(img(path).size(SIZE).rounded_full())
        })
}

fn name() -> String {
    env::var("USER").unwrap_or_else(|_| "você".to_owned())
}

pub fn agent(face: &Face) -> Div {
    author(
        circle(theme::skin(face).wash).child(emblem(face)),
        face.name,
    )
}

pub fn emblem(face: &Face) -> Icon {
    Icon::empty()
        .data(face.icon)
        .size(theme::size(16.))
        .text_color(rgb(theme::skin(face).tint))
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

fn photo() -> Option<PathBuf> {
    let home = env::home_dir()?;
    [".face", ".face.icon"]
        .map(|name| home.join(name))
        .into_iter()
        .find(|path| path.is_file())
}
