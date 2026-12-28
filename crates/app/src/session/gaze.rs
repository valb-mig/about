use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::ElementExt as _;
use gpui_kit::base::motion::{Transition, transition};
use gpui_kit::*;

use super::sheet::Sheet;

const DIM: f32 = 0.6;
const FADE: Duration = Duration::from_millis(200);
const SLACK: Pixels = px(1.);

pub type Span = (usize, Range<Pixels>);

#[derive(Default)]
pub struct Gaze {
    on: Option<usize>,
    under: Option<usize>,
    pub spans: Rc<RefCell<Vec<Span>>>,
}

impl Gaze {
    fn away(&self, index: usize) -> bool {
        self.on.is_some_and(|on| on != index) && self.under != Some(index)
    }

    pub fn aim(&mut self, index: usize) {
        self.on = self.on.map(|_| index);
    }

    pub fn rest(&mut self) {
        self.under = None;
    }

    pub fn light(&self, index: usize, sheet: Entity<Sheet>, child: AnyElement) -> Light {
        Light {
            index,
            away: self.away(index),
            sheet,
            spans: self.spans.clone(),
            child,
        }
    }
}

#[derive(IntoElement)]
pub struct Light {
    index: usize,
    away: bool,
    sheet: Entity<Sheet>,
    spans: Rc<RefCell<Vec<Span>>>,
    child: AnyElement,
}

impl RenderOnce for Light {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (index, spans) = (self.index, self.spans);
        let (sheet, left) = (self.sheet.clone(), self.sheet);
        let light = if self.away { DIM } else { 1. };
        let light = transition(
            ElementId::from(("light", index)),
            light,
            Transition::new(FADE),
            window,
            cx,
        );
        div()
            .id(("lit", index))
            .opacity(light)
            .on_mouse_move(move |_, _, cx| {
                sheet.update(cx, |sheet, cx| sheet.point(index, true, cx));
            })
            .on_hover(move |over, _, cx| {
                if !over {
                    left.update(cx, |sheet, cx| sheet.point(index, false, cx));
                }
            })
            .child(self.child)
            .on_prepaint(move |bounds, _, _| {
                let span = bounds.top()..bounds.bottom();
                spans.borrow_mut().push((index, span));
            })
    }
}

impl Sheet {
    fn point(&mut self, index: usize, over: bool, cx: &mut Context<Self>) {
        let here = self.gaze.under == Some(index);
        if here != over {
            self.gaze.under = over.then_some(index);
            cx.notify();
        }
    }

    pub(super) fn look(&mut self, page: Range<Pixels>, spans: &[Span], cx: &mut Context<Self>) {
        let view = self.scroll.viewport_bounds();
        let view = view.top()..view.bottom();
        if let Some(by) = self.trail.climb.take() {
            let room = page.end + self.room.height / 2. - view.end;
            self.carry(by.min(room.max(px(0.))), cx);
        }
        let on = sight(&page, &view).and_then(|line| {
            let writing = self.trail.on && !self.session.idle();
            match writing {
                true => spans.last().map(|(index, _)| *index),
                false => nearest(spans, line),
            }
        });
        if self.gaze.on != on {
            self.gaze.on = on;
            cx.notify();
        }
    }
}

fn sight(page: &Range<Pixels>, view: &Range<Pixels>) -> Option<Pixels> {
    let height = view.end - view.start;
    let above = (view.start - page.start).max(px(0.));
    let below = (page.end - view.end).max(px(0.));
    let hidden = above + below;
    if hidden <= SLACK {
        return None;
    }
    let third = height / 3.;
    let line = if hidden < height {
        height * (above / hidden)
    } else {
        above.min(third).max(height - below)
    };
    Some(view.start + line)
}

fn nearest(spans: &[Span], line: Pixels) -> Option<usize> {
    let gap = |span: &Range<Pixels>| (span.start - line).max(line - span.end).max(px(0.));
    let near = spans
        .iter()
        .min_by(|(_, one), (_, two)| gap(one).as_f32().total_cmp(&gap(two).as_f32()));
    near.map(|(index, _)| *index)
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Pixels, px};

    use super::{Gaze, nearest, sight};

    const VIEW: std::ops::Range<Pixels> = px(100.)..px(700.);

    fn line(above: f32, below: f32) -> Option<Pixels> {
        sight(&(px(100. - above)..px(700. + below)), &VIEW)
    }

    #[test]
    fn a_page_that_fits_has_no_focus() {
        assert_eq!(line(0., 0.), None);
        assert_eq!(line(-40., -200.), None);
    }

    #[test]
    fn the_line_starts_at_the_top_rests_and_ends_at_the_bottom() {
        assert_eq!(line(0., 2000.), Some(px(100.)));
        assert_eq!(line(120., 2000.), Some(px(220.)));
        assert_eq!(line(900., 1100.), Some(px(300.)));
        assert_eq!(line(2000., 100.), Some(px(600.)));
        assert_eq!(line(2000., -300.), Some(px(700.)));
    }

    #[test]
    fn a_short_scroll_still_reaches_both_ends() {
        let near = |above, below, place: f32| {
            let line = line(above, below).unwrap();
            assert!((line - px(place)).abs() < px(0.1), "{line:?}");
        };
        near(0., 60., 100.);
        near(30., 30., 400.);
        near(60., 0., 700.);
        near(200., 400., 300.);
    }

    #[test]
    fn the_message_under_the_mouse_is_lit_too() {
        let mut gaze = Gaze {
            on: Some(3),
            under: Some(1),
            ..Gaze::default()
        };
        assert_eq!(
            [1, 2, 3].map(|index| gaze.away(index)),
            [false, true, false]
        );
        gaze.rest();
        assert_eq!([1, 2, 3].map(|index| gaze.away(index)), [true, true, false]);
        assert!(!Gaze::default().away(1));
    }

    #[test]
    fn the_closest_message_is_the_one_in_focus() {
        let spans = [
            (4, px(0.)..px(80.)),
            (5, px(100.)..px(600.)),
            (6, px(600.)..px(700.)),
        ];
        assert_eq!(nearest(&spans, px(300.)), Some(5));
        assert_eq!(nearest(&spans, px(85.)), Some(4));
        assert_eq!(nearest(&spans, px(900.)), Some(6));
        assert_eq!(nearest(&[], px(900.)), None);
    }
}
