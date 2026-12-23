use about_core::place::target;
use gpui_kit::component::text::TextView;
use gpui_kit::*;

use super::code;
use crate::theme;

struct Pointed(Option<SharedString>);

impl Global for Pointed {}

pub fn prose(text: TextView, size: Rems) -> Div {
    div()
        .font(theme::font(theme::AGENT, FontWeight::NORMAL))
        .text_size(size)
        .line_height(relative(1.6))
        .text_color(rgb(theme::palette().graphite))
        .child(
            text.selectable(true)
                .style(code::block())
                .inline_code_style(code::inline(size))
                .on_link_click(|link, _, _, cx| follow(link, cx))
                .on_link_hover(|link, _, cx| cx.set_global(Pointed(link.cloned()))),
        )
}

fn follow(link: &str, cx: &App) {
    match target(link) {
        Some(path) if path.is_dir() => cx.open_with_system(&path),
        Some(path) => cx.reveal_path(&path),
        None => cx.open_url(link),
    }
}

pub fn pointed(cx: &App) -> Option<SharedString> {
    cx.try_global::<Pointed>()?.0.clone()
}
