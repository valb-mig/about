use std::rc::Rc;

use about_core::agent::{Engine, Face, Step};
use about_core::place::target;
use gpui_kit::base::{SelectableText, TextSelection};
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::text::{TextView, TextViewState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::fork::{self, FORK, Forker};
use super::tools::header;
use crate::{theme, ui};

pub fn user(index: usize, text: &str) -> Div {
    entry(ui::user()).child(
        written(div())
            .child(SelectableText::new(("turn", index), text.to_owned()).in_paint_order()),
    )
}

pub fn agent(
    index: usize,
    face: &Face,
    engine: Option<&Engine>,
    tools: &[Step],
    aside: Option<Div>,
    reply: &Entity<TextViewState>,
    forker: Option<Forker>,
) -> Div {
    let group = SharedString::from(format!("reply-{index}"));
    let fork = forker.map(|forker| fork::button(index, group.clone(), forker));
    entry(header(ui::agent(face, engine), tools, fork))
        .group(group)
        .children(aside)
        .child(ui::prose(
            TextView::new(reply).stream_fade(true),
            theme::size(17.),
        ))
}

pub type Asker = Rc<dyn Fn(String, &mut App)>;

pub fn menu(
    index: usize,
    body: Div,
    text: &str,
    asker: Option<Asker>,
    forker: Option<Forker>,
) -> impl IntoElement + use<> {
    let text = SharedString::from(text.to_owned());
    body.id(("entry", index))
        .test_support()
        .context_menu(move |menu, window, cx| {
            let text = text.clone();
            let selected = TextSelection::has_selection(window, cx);
            let menu = menu.when_some(ui::pointed(cx), |menu, link| {
                let (label, text) = match target(&link) {
                    Some(path) => ("Copiar caminho", path.display().to_string()),
                    None => ("Copiar link", link.to_string()),
                };
                let copy = PopupMenuItem::new(label).on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()))
                });
                menu.item(copy).separator()
            });
            menu.item(ui::copy(selected))
                .item(
                    PopupMenuItem::new("Copiar mensagem").on_click(move |_, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()))
                    }),
                )
                .when_some(asker.clone(), |menu, asker| {
                    let passage = TextSelection::selected_text(window, cx);
                    let label = if passage.trim().is_empty() {
                        "Abrir subsessão"
                    } else {
                        "Perguntar sobre o trecho"
                    };
                    let ask = PopupMenuItem::new(label)
                        .on_click(move |_, _, cx| asker(passage.clone(), cx));
                    menu.separator().item(ask)
                })
                .when_some(forker.clone(), |menu, forker| {
                    menu.item(PopupMenuItem::new(FORK).on_click(move |_, _, cx| forker(cx)))
                })
        })
}

pub fn entry(author: impl IntoElement) -> Div {
    div().flex().flex_col().gap_2().child(author)
}

pub fn written(element: Div) -> Div {
    element
        .font(theme::font(theme::USER, FontWeight::MEDIUM))
        .text_size(theme::size(20.))
        .line_height(theme::size(30.))
        .text_color(rgb(theme::palette().ink))
}
