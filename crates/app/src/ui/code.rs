use gpui_kit::component::text::TextViewStyle;
use gpui_kit::*;

use crate::theme;

const SCALE: f32 = 0.84;

pub fn inline(size: Rems) -> StyleRefinement {
    StyleRefinement::default()
        .font_features(FontFeatures::disable_ligatures())
        .text_size(rems(size.0 * SCALE))
        .text_color(rgb(theme::palette().ink))
        .bg(rgb(theme::palette().desk))
        .rounded(px(5.))
        .px(px(5.))
        .py(px(2.))
}

pub fn block() -> TextViewStyle {
    TextViewStyle::default().code_block(
        StyleRefinement::default()
            .font_features(FontFeatures::disable_ligatures())
            .text_size(theme::size(14.))
            .text_color(rgb(theme::palette().ink))
            .border_0()
            .rounded(px(10.)),
    )
}

pub fn raw(text: impl Into<SharedString>, size: Rems) -> Div {
    div()
        .font_family(theme::CODE)
        .font_features(FontFeatures::disable_ligatures())
        .text_size(size)
        .line_height(relative(1.45))
        .text_color(rgb(theme::palette().graphite))
        .child(text.into())
}
