use std::rc::Rc;

use about_core::context::Context;
use gpui_kit::component::StyledExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;
use similar::{ChangeTag, TextDiff};

use super::{field, prose};
use crate::theme;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accept(Option<String>),
    Edit,
    Refuse,
}

pub type Judge = Rc<dyn Fn(Verdict, &mut Window, &mut App)>;

pub fn proposal(
    context: &Context,
    draft: Option<&Entity<TextareaState>>,
    judge: &Judge,
) -> Option<Div> {
    let proposed = &context.proposal.as_ref()?.text;
    let title = if context.settled() {
        format!("Mudar o contexto {}", context.name)
    } else {
        format!("Criar o contexto {}", context.name)
    };
    let act = |id: &'static str, label: &'static str, verdict: Verdict| {
        let judge = judge.clone();
        Button::new(id)
            .label(label)
            .on_click(move |_, window, cx| judge(verdict.clone(), window, cx))
    };
    let buttons = div().flex().gap_2();
    let (body, buttons) = match draft {
        Some(input) => {
            let (input, judge) = (input.clone(), judge.clone());
            let save = Button::new("accept")
                .primary()
                .label("Aprovar assim")
                .on_click({
                    let input = input.clone();
                    move |_, window, cx| {
                        let text = input.read(cx).value().to_string();
                        judge(Verdict::Accept(Some(text)), window, cx)
                    }
                });
            (
                field(
                    &input,
                    Textarea::new(&input).context_menu(|menu, _, _| menu),
                )
                .into_any_element(),
                buttons.child(save),
            )
        }
        None => (
            if context.settled() {
                changes(&context.text, proposed)
            } else {
                let id = ElementId::NamedInteger("proposed".into(), context.id.as_u64_pair().1);
                prose(TextView::markdown(id, proposed.clone()), theme::size(16.))
            }
            .into_any_element(),
            buttons
                .child(act("accept", "Aprovar", Verdict::Accept(None)).primary())
                .child(act("edit", "Editar antes", Verdict::Edit)),
        ),
    };
    Some(
        div()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(theme::palette().pencil))
            .bg(rgb(theme::palette().paper))
            .child(
                div()
                    .text_size(theme::size(16.))
                    .font_semibold()
                    .child(title),
            )
            .child(body)
            .child(buttons.child(act("refuse", "Recusar", Verdict::Refuse).ghost())),
    )
}

fn changes(old: &str, new: &str) -> Div {
    let diff = TextDiff::from_lines(old, new);
    let lines = diff.iter_all_changes().filter_map(|change| {
        let text = change.value().trim_end().to_owned();
        let gone = change.tag() == ChangeTag::Delete;
        if text.is_empty() {
            let fresh = change.tag() == ChangeTag::Insert;
            let gap = div()
                .h(px(8.))
                .when(fresh, |this| this.bg(rgb(theme::palette().pencil_wash)));
            return (!gone).then_some(gap);
        }
        let line = div().px_3().py(px(2.)).child(text);
        Some(match change.tag() {
            ChangeTag::Equal => line,
            ChangeTag::Delete => line.line_through().text_color(rgb(theme::palette().faded)),
            ChangeTag::Insert => line
                .bg(rgb(theme::palette().pencil_wash))
                .text_color(rgb(theme::palette().ink)),
        })
    });
    div()
        .flex()
        .flex_col()
        .py_3()
        .rounded(px(6.))
        .bg(rgb(theme::palette().desk))
        .font(theme::font(theme::AGENT, FontWeight::NORMAL))
        .text_size(theme::size(16.))
        .line_height(theme::size(25.))
        .text_color(rgb(theme::palette().graphite))
        .children(lines.collect::<Vec<_>>())
}
