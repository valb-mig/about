use about_core::agent::{Ask, Step};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{ActiveTheme as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::turn;
use crate::theme;

pub fn band(step: Option<&Step>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .min_w_0()
        .h(px(32.))
        .pl_3()
        .rounded(px(6.))
        .bg(rgb(theme::WORK_SOFT))
        .child(
            div()
                .flex_none()
                .size(px(8.))
                .rounded_full()
                .bg(rgb(theme::WORK)),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(13.))
                .font_medium()
                .child(doing(step)),
        )
}

pub fn ask(ask: &Ask, cx: &App) -> Div {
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
                .text_size(px(16.))
                .child(question(&ask.step)),
        )
        .child(match ask.step {
            Step::Plan => div()
                .id("plan")
                .max_h(px(420.))
                .overflow_y_scroll()
                .font(theme::font(theme::AGENT, FontWeight::NORMAL))
                .text_size(px(16.))
                .line_height(relative(1.55))
                .text_color(rgb(theme::GRAPHITE))
                .child(turn::prose(TextView::markdown(
                    "plan-text",
                    ask.detail.clone(),
                )))
                .into_any_element(),
            _ => div()
                .font_family(cx.theme().mono_font_family.clone())
                .text_size(px(13.))
                .text_color(rgb(theme::GRAPHITE))
                .child(ask.detail.clone())
                .into_any_element(),
        })
}

pub fn replies(step: &Step) -> (&'static str, &'static str) {
    match step {
        Step::Plan => ("Seguir com o plano", "Ainda não"),
        _ => ("Permitir uma vez", "Negar"),
    }
}

fn doing(step: Option<&Step>) -> String {
    match step {
        None => "Pensando".to_owned(),
        Some(Step::Write) => "Escrevendo".to_owned(),
        Some(Step::Read(file)) => format!("Lendo {file}"),
        Some(Step::Edit(file)) => format!("Mexendo em {file}"),
        Some(Step::Run(what)) if what.is_empty() => "Rodando um comando".to_owned(),
        Some(Step::Run(what) | Step::Delegate(what)) => what.clone(),
        Some(Step::Search) => "Procurando nos arquivos".to_owned(),
        Some(Step::Plan) => "Fechando o plano".to_owned(),
        Some(Step::Web) => "Pesquisando na web".to_owned(),
        Some(Step::Other(_)) => "Trabalhando".to_owned(),
    }
}

fn question(step: &Step) -> String {
    match step {
        Step::Write => "Posso escrever?".to_owned(),
        Step::Read(file) => format!("Posso ler {file}?"),
        Step::Edit(file) => format!("Posso alterar {file}?"),
        Step::Run(what) if what.is_empty() => "Posso rodar um comando?".to_owned(),
        Step::Run(what) => format!("Posso rodar um comando? {what}"),
        Step::Search => "Posso procurar nos arquivos?".to_owned(),
        Step::Plan => "Posso seguir com este plano?".to_owned(),
        Step::Web => "Posso acessar a web?".to_owned(),
        Step::Delegate(what) => format!("Posso abrir uma subsessão? {what}"),
        Step::Other(tool) => format!("Posso usar {tool}?"),
    }
}
