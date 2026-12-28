use about_core::agent::{Engine, Face};
use about_infra::os;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{enter, summary};
use crate::theme;

pub const FACE: f32 = 28.;
const SIZE: Rems = theme::size(FACE);

fn author(avatar: impl IntoElement, name: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .text_size(theme::size(14.))
        .font_semibold()
        .child(avatar)
        .child(name)
}

pub fn user() -> Div {
    author(face(), name())
}

pub fn sender() -> Div {
    let name = div().child(name());
    author(face(), enter("sender", Point::default(), name))
}

pub fn face() -> Div {
    let face = match os::photo() {
        Some(path) => {
            let photo = img(path).size(SIZE).rounded_full();
            circle(theme::BACKING).child(photo)
        }
        None => {
            let initial = name().chars().take(1).collect::<String>().to_uppercase();
            circle(theme::palette().ink)
                .text_color(rgb(theme::palette().paper))
                .child(initial)
        }
    };
    let ring = div()
        .absolute()
        .inset(px(-1.))
        .rounded_full()
        .border_1()
        .border_color(rgba(theme::palette().ring));
    div()
        .relative()
        .flex_none()
        .size(SIZE)
        .child(face)
        .child(ring)
}

fn name() -> String {
    os::user().unwrap_or_else(|| "você".to_owned())
}

pub fn agent(face: &Face, engine: Option<&Engine>) -> Div {
    author(
        circle(theme::skin(face).wash).child(emblem(face)),
        face.name,
    )
    .children(engine.map(|engine| {
        div()
            .id("engine")
            .test_support()
            .text_size(theme::size(12.))
            .font_normal()
            .text_color(rgb(theme::palette().faded))
            .child(summary(engine))
    }))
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
