use std::time::{Duration, Instant};

use gpui_kit::*;

use super::sheet::{ROW, Sheet};
use crate::theme;

const STRIDE: f32 = ROW * 2.;
const DRAG: Duration = Duration::from_millis(70);
const STILL: Pixels = px(0.5);

pub struct Glide {
    left: Pixels,
    last: Instant,
}

impl Glide {
    fn new(by: Pixels, now: Instant) -> Self {
        Self {
            left: by,
            last: now,
        }
    }

    fn push(&mut self, by: Pixels) {
        let turns = (self.left < px(0.)) != (by < px(0.));
        self.left = if turns { by } else { self.left + by };
    }

    fn step(&mut self, now: Instant) -> Pixels {
        let time = (now - self.last).as_secs_f32() / DRAG.as_secs_f32();
        self.last = now;
        let left = self.left * (-time).exp();
        let left = if left.abs() < STILL { px(0.) } else { left };
        let moved = self.left - left;
        self.left = left;
        moved
    }
}

impl Sheet {
    pub(super) fn nudge(&mut self, strides: f32, cx: &mut Context<Self>) -> bool {
        if self.composing() {
            return false;
        }
        let by = theme::pixels(STRIDE, cx) * strides;
        if cx.reduce_motion() {
            self.shift(by);
        } else if let Some(glide) = &mut self.trail.glide {
            glide.push(by);
        } else {
            let now = cx.background_executor().now();
            self.trail.glide = Some(Glide::new(by, now));
        }
        cx.notify();
        true
    }

    pub(super) fn glide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let Some(glide) = &mut self.trail.glide else {
            return;
        };
        let by = glide.step(now);
        if glide.left == px(0.) {
            self.trail.glide = None;
        } else {
            window.request_animation_frame();
        }
        self.shift(by);
    }

    fn shift(&mut self, by: Pixels) {
        self.trail.push(by);
        self.scroll.scroll_by(by);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui_kit::px;

    use super::{DRAG, Glide};

    #[test]
    fn it_slows_down_and_covers_the_whole_way() {
        let start = Instant::now();
        let mut glide = Glide::new(px(60.), start);
        let frame = Duration::from_millis(16);
        let steps = (1..60).map(|index| glide.step(start + frame * index));
        let steps = steps.collect::<Vec<_>>();
        assert!(steps[0] < px(20.) && steps[1] < steps[0]);
        let whole = steps.iter().fold(px(0.), |whole, step| whole + *step);
        assert!((whole - px(60.)).abs() < px(0.01));
        assert_eq!(glide.left, px(0.));
    }

    #[test]
    fn the_pace_is_the_same_at_any_frame_rate() {
        let start = Instant::now();
        let (mut slow, mut fast) = (Glide::new(px(60.), start), Glide::new(px(60.), start));
        slow.step(start + DRAG);
        for part in 1..=10 {
            fast.step(start + DRAG * part / 10);
        }
        assert!((slow.left - fast.left).abs() < px(0.01));
    }

    #[test]
    fn a_held_key_adds_up_and_the_other_way_turns_at_once() {
        let mut glide = Glide::new(px(60.), Instant::now());
        glide.push(px(60.));
        assert_eq!(glide.left, px(120.));
        glide.push(px(-60.));
        assert_eq!(glide.left, px(-60.));
    }
}
