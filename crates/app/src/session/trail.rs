use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::*;

use super::glide::Glide;
use super::sheet::{BREATH, REST, Sheet};

const SLACK: Pixels = px(2.);
const NEAR: Pixels = px(40.);
const STEP: Pixels = px(1.5);
const FAR: Pixels = px(240.);
const PACE: f32 = 0.2;

#[derive(Default)]
pub struct Trail {
    pub on: bool,
    pub glide: Option<Glide>,
    pub climb: Option<Pixels>,
    pub fold: Option<(usize, Pixels)>,
    pub tail: Option<Pixels>,
    touched: Rc<Cell<bool>>,
    seen: ListOffset,
}

impl Trail {
    pub fn over(list: &ListState) -> Self {
        let trail = Self::default();
        let touched = trail.touched.clone();
        list.set_scroll_handler(move |_, _, _| touched.set(true));
        trail
    }

    pub fn start(&mut self) {
        self.on = true;
        self.glide = None;
        self.climb = None;
        self.fold = None;
        self.touched.set(false);
    }

    pub fn push(&mut self, by: Pixels) {
        if by < px(0.) {
            self.on = false;
        } else if by > px(0.) {
            self.touched.set(true);
        }
    }

    pub fn rest(&mut self, on: bool) {
        self.start();
        self.on = on;
        self.seen = ListOffset {
            item_ix: REST,
            offset_in_item: px(0.),
        };
    }

    fn watch(&mut self, list: &ListState, tail: Pixels) {
        let now = list.logical_scroll_top();
        let before = std::mem::replace(&mut self.seen, now);
        if !self.touched.take() && !list.is_scrollbar_dragging() {
            return;
        }
        let moved = now.offset_in_item - before.offset_in_item;
        let up = now.item_ix < before.item_ix || (now.item_ix == before.item_ix && moved < -SLACK);
        if up {
            self.on = false;
        } else if tail <= list.viewport_bounds().bottom() + NEAR {
            self.on = true;
        }
    }
}

impl Sheet {
    pub(super) fn chase(&mut self, tail: Pixels, cx: &mut Context<Self>) {
        let edge = self.scroll.viewport_bounds().bottom();
        self.trail.watch(&self.scroll, tail);
        if self.trail.on && self.follow(self.ease(tail, edge, cx), cx) {
            self.trail.seen = self.scroll.logical_scroll_top();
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
