use gpui_kit::*;

use super::sheet::Sheet;

const SLACK: Pixels = px(2.);
const NEAR: Pixels = px(40.);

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
        if self.trail.on && self.follow(tail, cx) {
            self.trail.start();
        }
    }
}
