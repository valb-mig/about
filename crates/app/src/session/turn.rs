use gpui_kit::base::input::{Copy, Paste};
use gpui_kit::base::{SelectableText, TextSelection};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::text::{TextView, TextViewState};
use gpui_kit::*;

use crate::{theme, ui};

pub fn user(index: usize, text: &str) -> Div {
    entry(ui::user()).child(
        written(div())
            .child(SelectableText::new(("turn", index), text.to_owned()).in_paint_order()),
    )
}

pub fn agent(reply: &Entity<TextViewState>) -> Div {
    entry(ui::claude()).child(
        div()
            .max_w(px(620.))
            .font(theme::font(theme::AGENT, FontWeight::NORMAL))
            .text_size(px(17.))
            .line_height(relative(1.6))
            .text_color(rgb(theme::GRAPHITE))
            .child(prose(TextView::new(reply))),
    )
}

pub fn menu(index: usize, body: Div, text: &str) -> impl IntoElement + use<> {
    let text = SharedString::from(text.to_owned());
    body.id(("entry", index))
        .test_support()
        .context_menu(move |menu, window, cx| {
            let text = text.clone();
            let selected = TextSelection::has_selection(window, cx);
            menu.menu_with_disabled("Copiar", Box::new(Copy), !selected)
                .item(
                    PopupMenuItem::new("Copiar mensagem").on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                    }),
                )
                .separator()
                .menu("Colar", Box::new(Paste))
        })
}

pub fn prose(text: TextView) -> TextView {
    text.selectable(true).inline_code_style(
        StyleRefinement::default()
            .bg(transparent_black())
            .text_color(rgb(theme::INK)),
    )
}

pub fn entry(author: impl IntoElement) -> Div {
    div().flex().flex_col().gap_2().child(author)
}

pub fn written(element: Div) -> Div {
    element
        .font(theme::font(theme::USER, FontWeight::MEDIUM))
        .text_size(px(20.))
        .line_height(px(30.))
        .text_color(rgb(theme::INK))
}
