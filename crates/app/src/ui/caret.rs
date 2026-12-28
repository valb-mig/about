use std::time::{Duration, Instant};

use gpui_kit::component::input::InputEvent;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::menu::Writing;
use super::motion::ease;
use crate::theme;

const WIDTH: Pixels = px(1.5);
const ARM: Pixels = px(3.5);
const GLIDE: Duration = Duration::from_millis(80);
const NEAR: Pixels = px(160.);
const STILL: Pixels = px(0.1);

const LIT: Duration = Duration::from_millis(600);
const FADE: Duration = Duration::from_millis(150);
const DARK: Duration = Duration::from_millis(300);
const BEAT: Duration = Duration::from_millis(1200);
const BEATS: u32 = 8;

#[derive(IntoElement)]
pub struct Caret<W: Writing>(Entity<W>);

pub fn caret<W: Writing>(state: &Entity<W>) -> Caret<W> {
    Caret(state.clone())
}

impl<W: Writing> RenderOnce for Caret<W> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.0;
        let pen = window.use_keyed_state(("caret", state.entity_id()), cx, |_, cx| Pen {
            stroke: None,
            wake: Task::ready(()),
            _edits: cx.subscribe(&state, |pen: &mut Pen, _, event, cx| {
                if let (InputEvent::Change, Some(stroke)) = (event, &mut pen.stroke) {
                    stroke.active = cx.background_executor().now();
                }
            }),
        });
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let shown = window.is_window_active() && state.focus_handle(cx).is_focused(window);
                let place = state.read(cx).caret().filter(|_| shown);
                pen.update(cx, |pen, cx| pen.draw(place, window, cx));
            },
        )
        .absolute()
        .size_0()
    }
}

pub struct Place {
    pub caret: Bounds<Pixels>,
    pub field: Bounds<Pixels>,
}

struct Pen {
    stroke: Option<Stroke>,
    wake: Task<()>,
    _edits: Subscription,
}

impl Pen {
    fn draw(&mut self, place: Option<Place>, window: &mut Window, cx: &mut Context<Self>) {
        self.wake = Task::ready(());
        let Some(Place { caret, field }) = place else {
            self.stroke = None;
            return;
        };
        let now = cx.background_executor().now();
        let spot = caret.origin - field.origin;
        let stroke = self.stroke.get_or_insert_with(|| Stroke::new(spot, now));
        stroke.aim(spot, now);
        let (at, light, next) = if cx.reduce_motion() {
            (spot, 1., Next::Rest)
        } else {
            let (light, next) = stroke.light(now);
            (stroke.at(now), light, next)
        };
        let gliding = at != spot;
        let mut left = field.left() + at.x - WIDTH / 2.;
        if !gliding {
            left = (left * window.scale_factor()).round() / window.scale_factor();
        }
        let shape = Bounds::new(point(left, caret.top()), size(WIDTH, caret.size.height));
        let mask = field.extend(Edges {
            left: ARM + WIDTH,
            right: ARM + WIDTH,
            ..Default::default()
        });
        window.with_content_mask(Some(ContentMask { bounds: mask }), |window| {
            let ink = rgb(theme::palette().pencil).opacity(light);
            if let Some(beam) = beam(shape) {
                window.paint_path(beam, ink);
            }
        });
        match next {
            _ if gliding => window.request_animation_frame(),
            Next::Frame => window.request_animation_frame(),
            Next::After(delay) => {
                let timer = cx.background_executor().timer(delay);
                self.wake = cx.spawn(async move |pen, cx| {
                    timer.await;
                    pen.update(cx, |_, cx| cx.notify()).ok();
                });
            }
            Next::Rest => {}
        }
    }
}

fn beam(shape: Bounds<Pixels>) -> Option<Path> {
    let middle = shape.center().x;
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: WIDTH.into(),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    }));
    for side in [-1., 1.] {
        let tip = middle + ARM * side;
        let (top, bottom) = (shape.top() + WIDTH / 2., shape.bottom() - WIDTH / 2.);
        path.move_to(point(tip, top));
        path.curve_to(point(middle, top + ARM), point(middle, top));
        path.line_to(point(middle, bottom - ARM));
        path.curve_to(point(tip, bottom), point(middle, bottom));
    }
    path.build().ok()
}

#[derive(Debug, PartialEq)]
enum Next {
    Frame,
    After(Duration),
    Rest,
}

struct Stroke {
    from: Point<Pixels>,
    to: Point<Pixels>,
    moved: Instant,
    active: Instant,
}

impl Stroke {
    fn new(spot: Point<Pixels>, now: Instant) -> Self {
        Self {
            from: spot,
            to: spot,
            moved: now,
            active: now,
        }
    }

    fn aim(&mut self, spot: Point<Pixels>, now: Instant) {
        let (across, down) = ((spot.x - self.to.x).abs(), (spot.y - self.to.y).abs());
        if across <= STILL && down <= STILL {
            self.to = spot;
            return;
        }
        let glides = down <= STILL && across <= NEAR;
        self.from = if glides { self.at(now) } else { spot };
        self.to = spot;
        self.moved = now;
        self.active = now;
    }

    fn at(&self, now: Instant) -> Point<Pixels> {
        let time = part(now - self.moved, GLIDE);
        if time >= 1. || self.from == self.to {
            return self.to;
        }
        point(
            self.from.x + (self.to.x - self.from.x) * ease(time),
            self.to.y,
        )
    }

    fn light(&self, now: Instant) -> (f32, Next) {
        let idle = now - self.active;
        if idle >= BEAT * BEATS {
            return (1., Next::Rest);
        }
        let beat = Duration::from_nanos((idle.as_nanos() % BEAT.as_nanos()) as u64);
        let (out, dark) = (LIT + FADE, LIT + FADE + DARK);
        if beat < LIT {
            (1., Next::After(LIT - beat))
        } else if beat < out {
            (1. - part(beat - LIT, FADE), Next::Frame)
        } else if beat < dark {
            (0., Next::After(dark - beat))
        } else {
            (part(beat - dark, FADE), Next::Frame)
        }
    }
}

fn part(elapsed: Duration, whole: Duration) -> f32 {
    (elapsed.as_secs_f32() / whole.as_secs_f32()).min(1.)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui_kit::{point, px};

    use super::{BEAT, BEATS, DARK, FADE, GLIDE, LIT, Next, Stroke};

    #[test]
    fn a_letter_slides_and_arrives() {
        let start = Instant::now();
        let mut stroke = Stroke::new(point(px(0.), px(5.)), start);
        stroke.aim(point(px(10.), px(5.)), start);
        let half = stroke.at(start + GLIDE / 2).x;
        assert!(half > px(5.) && half < px(10.));
        assert_eq!(stroke.at(start + GLIDE), point(px(10.), px(5.)));
    }

    #[test]
    fn fast_typing_goes_on_from_where_it_is() {
        let start = Instant::now();
        let mut stroke = Stroke::new(point(px(0.), px(0.)), start);
        stroke.aim(point(px(10.), px(0.)), start);
        let next = start + GLIDE / 2;
        let before = stroke.at(next);
        stroke.aim(point(px(20.), px(0.)), next);
        assert_eq!(stroke.at(next), before);
    }

    #[test]
    fn another_line_or_a_far_spot_is_a_jump() {
        let start = Instant::now();
        let mut stroke = Stroke::new(point(px(0.), px(0.)), start);
        for spot in [point(px(10.), px(27.)), point(px(400.), px(27.))] {
            stroke.aim(spot, start);
            assert_eq!(stroke.at(start), spot);
        }
    }

    #[test]
    fn it_breathes_and_then_rests_lit() {
        let start = Instant::now();
        let stroke = Stroke::new(point(px(0.), px(0.)), start);
        let light = |idle: Duration| stroke.light(start + idle);
        assert_eq!(light(Duration::ZERO), (1., Next::After(LIT)));
        assert_eq!(light(LIT + FADE), (0., Next::After(DARK)));
        assert_eq!(light(LIT + FADE / 2).1, Next::Frame);
        assert_eq!(light(BEAT), (1., Next::After(LIT)));
        assert_eq!(light(BEAT * BEATS), (1., Next::Rest));
    }
}
