use gpui_kit::*;

use super::sheet::{BREATH, Sheet};

const SLACK: Pixels = px(2.);
const NEAR: Pixels = px(40.);
const STEP: Pixels = px(1.5);
const FAR: Pixels = px(240.);
const PACE: f32 = 0.2;

#[derive(Default)]
pub struct Trail {
    pub on: bool,
    settling: bool,
    seen: ListOffset,
}

impl Trail {
    pub fn start(&mut self) {
        self.on = true;
        self.settling = true;
    }

    pub fn leave(&mut self) {
        self.on = false;
        self.settling = true;
    }

    fn watch(&mut self, now: ListOffset, tail: Pixels, edge: Pixels) {
        let before = std::mem::replace(&mut self.seen, now);
        if std::mem::take(&mut self.settling) {
            return;
        }
        let moved = now.offset_in_item - before.offset_in_item;
        let up = now.item_ix < before.item_ix || (now.item_ix == before.item_ix && moved < -SLACK);
        let down = now.item_ix > before.item_ix || moved > SLACK;
        if up {
            self.on = false;
        } else if down && tail <= edge + NEAR {
            self.on = true;
        }
    }
}

impl Sheet {
    pub(super) fn chase(&mut self, tail: Pixels, cx: &mut Context<Self>) {
        let edge = self.scroll.viewport_bounds().bottom();
        self.trail
            .watch(self.scroll.logical_scroll_top(), tail, edge);
        if self.trail.on && self.follow(self.ease(tail, edge, cx), cx) {
            self.trail.start();
        }
    }

    fn ease(&self, tail: Pixels, edge: Pixels, cx: &App) -> Pixels {
        let gap = tail + BREATH - edge;
        if cx.reduce_motion() || gap <= STEP {
            return tail;
        }
        tail - gap + (gap * PACE).max(STEP).max(gap - FAR)
    }
}
