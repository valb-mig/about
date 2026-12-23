use std::rc::Rc;

use about_core::agent::{Effort, Face, Mode, Offer, Tuning};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::agent;
use crate::theme;

pub type Change = Rc<dyn Fn(Tuning, &mut Window, &mut App)>;

pub fn tuner(face: &Face, offer: &Offer, tuning: &Tuning, change: Change) -> Div {
    let models = offer.models.clone();
    let efforts = offer.efforts.clone();
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(agent(face))
        .child(part("Modelo").child(strip(
            "model",
            offer.models.iter().map(|model| title(model)).collect(),
            offer.models.iter().position(|model| *model == tuning.model),
            {
                let (tuning, change) = (tuning.clone(), change.clone());
                move |index, window, cx| {
                    let model = models[index].clone();
                    change(
                        Tuning {
                            model,
                            ..tuning.clone()
                        },
                        window,
                        cx,
                    )
                }
            },
        )))
        .when(!efforts.is_empty(), |this| {
            let (tuning, change) = (tuning.clone(), change.clone());
            this.child(
                part("Esforço").child(strip(
                    "effort",
                    efforts.iter().map(|level| effort(*level).into()).collect(),
                    efforts
                        .iter()
                        .position(|level| Some(*level) == tuning.effort),
                    move |index, window, cx| {
                        let effort = Some(efforts[index]);
                        change(
                            Tuning {
                                effort,
                                ..tuning.clone()
                            },
                            window,
                            cx,
                        )
                    },
                )),
            )
        })
        .child(part("Modo").child(modes(offer, tuning, change)))
}

pub fn summary(tuning: &Tuning) -> String {
    let level = tuning
        .effort
        .map(|level| format!(", {}", effort(level).to_lowercase()))
        .unwrap_or_default();
    format!("{}{level}", title(&tuning.model))
}

pub fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Plan => "Só planeja",
        Mode::Ask => "Pergunta antes",
        Mode::Edit => "Edita sozinho",
        Mode::Auto => "Decide sozinho",
    }
}

fn modes(offer: &Offer, tuning: &Tuning, change: Change) -> impl IntoElement + use<> {
    let modes = offer.modes.clone();
    let tuning = tuning.clone();
    RadioGroup::vertical("mode")
        .selected_index(modes.iter().position(|item| *item == tuning.mode))
        .children(modes.iter().enumerate().map(|(index, item)| {
            Radio::new(("mode", index)).label(mode(*item)).child(
                div()
                    .text_size(theme::size(13.))
                    .text_color(rgb(theme::FADED))
                    .child(meaning(*item)),
            )
        }))
        .on_change(move |index, window, cx| {
            let mode = modes[*index];
            change(
                Tuning {
                    mode,
                    ..tuning.clone()
                },
                window,
                cx,
            )
        })
}

fn strip(
    id: &'static str,
    labels: Vec<SharedString>,
    chosen: Option<usize>,
    pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    TabBar::new(id)
        .segmented()
        .small()
        .w_full()
        .when_some(chosen, |this, index| this.selected_index(index))
        .children(
            labels
                .into_iter()
                .map(|label| Tab::new().label(label).flex_1()),
        )
        .on_click(move |index, window, cx| pick(*index, window, cx))
}

fn part(name: &'static str) -> Div {
    div().flex().flex_col().gap_2().child(
        div()
            .text_size(theme::size(14.))
            .font_semibold()
            .child(name),
    )
}

fn title(model: &str) -> SharedString {
    let mut letters = model.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect::<String>())
        .unwrap_or_default()
        .into()
}

fn effort(effort: Effort) -> &'static str {
    match effort {
        Effort::Low => "Baixo",
        Effort::Medium => "Médio",
        Effort::High => "Alto",
        Effort::Extra => "Extra",
        Effort::Max => "Máximo",
    }
}

fn meaning(mode: Mode) -> &'static str {
    match mode {
        Mode::Plan => "Lê e propõe, não altera nada",
        Mode::Ask => "Pede permissão para alterar",
        Mode::Edit => "Altera arquivos e pergunta o resto",
        Mode::Auto => "Escolhe quando precisa perguntar",
    }
}
