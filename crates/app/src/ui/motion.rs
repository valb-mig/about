use std::time::Duration;

use gpui_kit::component::shimmer::ShimmerText;
use gpui_kit::*;

const ENTER: Duration = Duration::from_millis(200);
const BREATH: Duration = Duration::from_millis(1800);
const FRAMES: f32 = 10.;

pub fn ease(time: f32) -> f32 {
    1. - (1. - time).powi(3)
}

pub fn enter<E>(id: impl Into<ElementId>, from: Point<Pixels>, element: E) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    approach(id, from, element, |element, time| element.opacity(time))
}

pub fn travel<E>(id: impl Into<ElementId>, from: Point<Pixels>, element: E) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    approach(id, from, element, |element, _| element)
}

fn approach<E>(
    id: impl Into<ElementId>,
    from: Point<Pixels>,
    element: E,
    look: impl Fn(E, f32) -> E + 'static,
) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    let motion = Animation::new(ENTER).with_easing(ease);
    element
        .with_animation(id, motion, move |element, time| {
            let left = 1. - time;
            let element = element.relative().left(from.x * left).top(from.y * left);
            look(element, time)
        })
        .into_any_element()
}

pub fn rise(id: impl Into<ElementId>, element: impl IntoElement) -> AnyElement {
    enter(id, point(px(0.), px(8.)), div().w_full().child(element))
}

pub fn ripple(text: impl Into<SharedString>) -> Div {
    div().flex().child(ShimmerText::new(text))
}

pub fn breathe<E>(id: impl Into<ElementId>, element: E) -> AnyElement
where
    E: IntoElement + Styled + 'static,
{
    let motion = Animation::new(BREATH).repeat_synced().with_max_fps(FRAMES);
    element
        .with_animation(id, motion, |element, time| {
            let wave = (time * std::f32::consts::TAU).cos() * 0.5 + 0.5;
            element.opacity(0.35 + wave * 0.65)
        })
        .into_any_element()
}
