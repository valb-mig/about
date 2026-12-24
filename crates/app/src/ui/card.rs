use gpui_kit::component::StyledExt as _;
use gpui_kit::*;

use crate::theme;

pub fn card(title: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(theme::palette().pencil))
        .child(
            div()
                .text_size(theme::size(16.))
                .font_semibold()
                .child(title),
        )
}
