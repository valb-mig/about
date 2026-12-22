use gpui_kit::component::text::TextView;
use gpui_kit::*;

use crate::theme;

struct Pointed(Option<SharedString>);

impl Global for Pointed {}

pub fn prose(text: TextView, size: Pixels) -> Div {
    let code = StyleRefinement::default()
        .bg(transparent_black())
        .text_color(rgb(theme::INK));
    div()
        .font(theme::font(theme::AGENT, FontWeight::NORMAL))
        .text_size(size)
        .line_height(relative(1.6))
        .text_color(rgb(theme::GRAPHITE))
        .child(
            text.selectable(true)
                .inline_code_style(code)
                .on_link_hover(|link, _, cx| cx.set_global(Pointed(link.cloned()))),
        )
}

pub fn pointed(cx: &App) -> Option<SharedString> {
    cx.try_global::<Pointed>()?.0.clone()
}
