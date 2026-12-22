use gpui_kit::*;

const EDGE: Pixels = px(8.);

pub fn margin(left: Pixels, width: Pixels) -> Stateful<Div> {
    div()
        .id("margin")
        .absolute()
        .top_0()
        .bottom_0()
        .left(left - EDGE)
        .w(width + EDGE * 2.)
        .px(EDGE)
        .overflow_y_scroll()
}
