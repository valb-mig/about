use about_core::agent::Step;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;
use crate::ui::Glyph;

const MOST: usize = 10;

struct Kit {
    glyph: Glyph,
    title: String,
    name: Option<String>,
    uses: Vec<String>,
}

pub fn header(author: Div, tools: &[Step], fork: Option<Div>) -> Div {
    let kits = kits(tools).into_iter().enumerate();
    div()
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .child(author.flex_none())
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_x_3()
                .children(fork)
                .children(kits.map(|(index, kit)| badge(index, kit))),
        )
}

fn badge(index: usize, kit: Kit) -> impl IntoElement {
    let count = kit.uses.len();
    let (title, uses) = (SharedString::from(kit.title), kit.uses);
    div()
        .id(("tool", index))
        .test_support()
        .flex()
        .items_center()
        .gap_1()
        .text_size(theme::size(12.))
        .text_color(rgb(theme::palette().faded))
        .hover(|style| style.text_color(rgb(theme::palette().ink)))
        .child(Icon::from(kit.glyph).size(theme::size(15.)))
        .children(kit.name)
        .when(count > 1, |this| this.child(count.to_string()))
        .tooltip(move |window, cx| {
            let (title, uses) = (title.clone(), uses.clone());
            Tooltip::element(move |_, _| {
                let named = uses.iter().filter(|what| !what.is_empty()).cloned();
                let left = uses.len().saturating_sub(MOST);
                div()
                    .max_w(px(360.))
                    .text_size(theme::size(13.))
                    .child(div().font_semibold().child(title.clone()))
                    .children(named.take(MOST).map(|what| div().truncate().child(what)))
                    .when(left > 0, |this| this.child(format!("e mais {left}")))
            })
            .build(window, cx)
        })
}

fn kits(tools: &[Step]) -> Vec<Kit> {
    let mut kits: Vec<Kit> = Vec::new();
    for step in tools {
        let Some((glyph, title, name, what)) = describe(step) else {
            continue;
        };
        match kits.iter_mut().find(|kit| kit.title == title) {
            Some(kit) => kit.uses.push(what),
            None => kits.push(Kit {
                glyph,
                title,
                name,
                uses: vec![what],
            }),
        }
    }
    kits
}

fn describe(step: &Step) -> Option<(Glyph, String, Option<String>, String)> {
    let plain =
        |glyph, title: &str, what: &str| Some((glyph, title.to_owned(), None, what.to_owned()));
    match step {
        Step::Read(file) => plain(Glyph::File, "Leu arquivos", file),
        Step::Edit(file) => plain(Glyph::Edit, "Alterou arquivos", file),
        Step::Run(what) => plain(Glyph::Terminal, "Rodou comandos", what),
        Step::Search(what) => plain(Glyph::Search, "Procurou nos arquivos", what),
        Step::Web(what) => plain(Glyph::Web, "Acessou a web", what),
        Step::Delegate(what) => plain(Glyph::Branch, "Abriu agentes", what),
        Step::Peers => plain(Glyph::Session, "Olhou as outras sessões", ""),
        Step::Propose(name) => plain(Glyph::Note, "Escreveu contextos", name),
        Step::Connector { server, tool } => Some((
            Glyph::Connector,
            format!("Usou {server} (MCP)"),
            Some(server.clone()),
            tool.clone(),
        )),
        Step::Other(name) => plain(Glyph::Tool, "Usou ferramentas", name),
        Step::Write | Step::Plan => None,
    }
}
