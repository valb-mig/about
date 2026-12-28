use std::ops::{Add, Mul, Sub};
use std::time::{Duration, Instant};

use gpui_kit::component::shimmer::ShimmerText;
use gpui_kit::*;

const ENTER: Duration = Duration::from_millis(200);
const BREATH: Duration = Duration::from_millis(1800);
const FRAMES: f32 = 10.;

pub fn ease(time: f32) -> f32 {
    1. - (1. - time).powi(3)
}

pub fn part(elapsed: Duration, whole: Duration) -> f32 {
    (elapsed.as_secs_f32() / whole.as_secs_f32()).min(1.)
}

#[derive(Clone, Copy)]
pub struct Slide<T> {
    from: T,
    pub to: T,
    since: Instant,
    span: Duration,
}

impl<T> Slide<T>
where
    T: Copy + PartialEq + Add<Output = T> + Sub<Output = T> + Mul<f32, Output = T>,
{
    pub fn new(from: T, to: T, span: Duration, now: Instant) -> Self {
        Self {
            from,
            to,
            since: now,
            span,
        }
    }

    pub fn still(spot: T, span: Duration, now: Instant) -> Self {
        Self::new(spot, spot, span, now)
    }

    pub fn aim(&mut self, to: T, now: Instant) {
        if to != self.to {
            *self = Self::new(self.at(now), to, self.span, now);
        }
    }

    pub fn at(&self, now: Instant) -> T {
        let time = part(now - self.since, self.span);
        if time >= 1. || self.from == self.to {
            return self.to;
        }
        self.from + (self.to - self.from) * ease(time)
    }

    pub fn moving(&self, now: Instant) -> bool {
        self.at(now) != self.to
    }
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
