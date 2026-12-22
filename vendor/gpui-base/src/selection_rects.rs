use std::cell::RefCell;

use gpui::{Bounds, Pixels, Window};

#[derive(Clone, Copy, Debug)]
pub struct SelectionRect {
    pub bounds: Bounds<Pixels>,
    pub mask: Bounds<Pixels>,
}

thread_local! {
    static RECTS: RefCell<Option<Vec<SelectionRect>>> = const { RefCell::new(None) };
}

pub fn collect() {
    RECTS.with_borrow_mut(|rects| *rects = Some(Vec::new()));
}

pub fn take() -> Vec<SelectionRect> {
    RECTS.with_borrow_mut(|rects| rects.as_mut().map(std::mem::take).unwrap_or_default())
}

pub(crate) fn offer(bounds: Bounds<Pixels>, window: &Window) -> bool {
    let mask = window.content_mask().bounds;
    RECTS.with_borrow_mut(|rects| match rects {
        Some(rects) => {
            rects.push(SelectionRect { bounds, mask });
            true
        }
        None => false,
    })
}
