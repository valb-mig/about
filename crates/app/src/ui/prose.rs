use gpui_kit::component::text::TextView;
use gpui_kit::*;

use crate::theme;

pub fn prose(text: TextView, size: Pixels) -> Div {
    let code = StyleRefinement::default()
        .bg(transparent_black())
        .text_color(rgb(theme::INK));
    div()
        .font(theme::font(theme::AGENT, FontWeight::NORMAL))
        .text_size(size)
        .line_height(relative(1.6))
        .text_color(rgb(theme::GRAPHITE))
        .child(text.selectable(true).inline_code_style(code))
}
