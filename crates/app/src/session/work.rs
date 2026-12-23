use std::rc::Rc;

use about_core::agent::{Ask, Step};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::{theme, ui};

const PLAN: Pixels = px(420.);
const DETAIL: Rems = theme::size(200.);

pub fn line(text: impl Into<SharedString>) -> Div {
    div()
        .truncate()
        .text_size(theme::size(14.))
        .text_color(rgb(theme::FADED))
        .child(text.into())
}

pub fn asking(
    ask: &Ask,
    scope: impl Into<ElementId>,
    reply: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let (allow, deny) = replies(&ask.step);
    let reply = Rc::new(reply);
    let button = |id: &'static str, label: &'static str, allow: bool| {
        let reply = reply.clone();
        Button::new(id)
            .label(label)
            .on_click(move |_, window, cx| reply(&allow, window, cx))
    };
    body(ask, cx).child(
        div()
            .id(scope)
            .flex()
            .gap_2()
            .child(button("allow", allow, true).primary())
            .child(button("deny", deny, false).ghost()),
    )
}

fn body(ask: &Ask, cx: &App) -> Div {
    let id = SharedString::from(format!("detail-{}", ask.id));
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(10.))
        .border_1()
        .border_color(rgb(theme::PENCIL))
        .child(
            div()
                .font_semibold()
                .text_size(theme::size(16.))
                .child(question(&ask.step)),
        )
        .child(match ask.step {
            Step::Plan => ui::scroller(
                id,
                PLAN,
                ui::prose(
                    TextView::markdown("plan-text", ask.detail.clone()),
                    theme::size(16.),
                ),
            ),
            _ => ui::scroller(
                id,
                DETAIL,
                div()
                    .font_family(cx.theme().mono_font_family.clone())
                    .text_size(theme::size(13.))
                    .line_height(theme::size(19.))
                    .text_color(rgb(theme::GRAPHITE))
                    .child(ask.detail.clone()),
            ),
        })
}

pub fn replies(step: &Step) -> (&'static str, &'static str) {
    match step {
        Step::Plan => ("Seguir com o plano", "Ainda não"),
        _ => ("Permitir uma vez", "Negar"),
    }
}

pub fn doing(step: Option<&Step>) -> String {
    match step {
        None => "Pensando".to_owned(),
        Some(Step::Write) => "Escrevendo".to_owned(),
        Some(Step::Read(file)) => format!("Lendo {file}"),
        Some(Step::Edit(file)) => format!("Mexendo em {file}"),
        Some(Step::Run(what)) if what.is_empty() => "Rodando um comando".to_owned(),
        Some(Step::Run(what) | Step::Delegate(what)) => what.clone(),
        Some(Step::Search(_)) => "Procurando nos arquivos".to_owned(),
        Some(Step::Peers) => "Olhando as outras sessões".to_owned(),
        Some(Step::Propose(name)) => format!("Escrevendo o contexto {name}"),
        Some(Step::Plan) => "Fechando o plano".to_owned(),
        Some(Step::Web(what)) if what.is_empty() => "Pesquisando na web".to_owned(),
        Some(Step::Web(what)) => format!("Vendo {what}"),
        Some(Step::Connector { server, tool }) => format!("Usando {server}: {tool}"),
        Some(Step::Other(_)) => "Trabalhando".to_owned(),
    }
}

pub fn question(step: &Step) -> String {
    match step {
        Step::Write => "Posso escrever?".to_owned(),
        Step::Read(file) => format!("Posso ler {file}?"),
        Step::Edit(file) => format!("Posso alterar {file}?"),
        Step::Run(what) if what.is_empty() => "Posso rodar um comando?".to_owned(),
        Step::Run(what) => format!("Posso rodar um comando? {what}"),
        Step::Search(_) => "Posso procurar nos arquivos?".to_owned(),
        Step::Peers => "Posso olhar as outras sessões?".to_owned(),
        Step::Propose(name) => format!("Posso escrever o contexto {name}?"),
        Step::Plan => "Posso seguir com este plano?".to_owned(),
        Step::Web(what) if what.is_empty() => "Posso acessar a web?".to_owned(),
        Step::Web(what) => format!("Posso acessar a web? {what}"),
        Step::Connector { server, tool } => format!("Posso usar {server}? {tool}"),
        Step::Delegate(what) => format!("Posso abrir uma subsessão? {what}"),
        Step::Other(tool) => format!("Posso usar {tool}?"),
    }
}
