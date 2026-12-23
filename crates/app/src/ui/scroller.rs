use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;

const FADE: Pixels = px(40.);

#[derive(IntoElement)]
pub struct Scroller {
    id: ElementId,
    tallest: Length,
    body: AnyElement,
}

pub fn scroller(
    id: impl Into<ElementId>,
    tallest: impl Into<Length>,
    body: impl IntoElement,
) -> Scroller {
    Scroller {
        id: id.into(),
        tallest: tallest.into(),
        body: body.into_any_element(),
    }
}

impl RenderOnce for Scroller {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| ScrollHandle::new());
        let scroll = state.read(cx).clone();
        let inner = div().id(self.id).test_support().max_h(self.tallest);
        fading(&scroll, inner.child(self.body))
    }
}

pub fn fading(scroll: &ScrollHandle, inner: impl StatefulInteractiveElement + IntoElement) -> Div {
    let (wheel, edges) = (scroll.clone(), scroll.clone());
    let veil = canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let most = edges.max_offset().y;
            let above = (-edges.offset().y).clamp(px(0.), most);
            let (top, bottom) = (above.min(FADE), (most - above).min(FADE));
            let mut fade = |origin, height, angle| {
                if height > px(0.) {
                    let area = Bounds::new(origin, size(bounds.size.width, height));
                    window.paint_quad(fill(area, shade(angle)));
                }
            };
            fade(bounds.origin, top, 180.);
            fade(bounds.bottom_left() - point(px(0.), bottom), bottom, 0.);
        },
    );
    div()
        .relative()
        .on_scroll(move |event, window, cx| {
            let delta = event.delta.pixel_delta(window.line_height()).y;
            let before = wheel.offset().y - delta;
            let most = wheel.max_offset().y;
            if (delta < px(0.) && before > -most) || (delta > px(0.) && before < px(0.)) {
                cx.stop_propagation();
            }
        })
        .child(inner.overflow_y_scroll().track_scroll(scroll))
        .child(veil.absolute().inset_0())
}

fn shade(angle: f32) -> Background {
    let paper = rgb(theme::palette().paper);
    let edge = linear_color_stop(paper, 0.);
    let clear = linear_color_stop(paper.alpha(0.), 1.);
    linear_gradient(angle, edge, clear)
}
