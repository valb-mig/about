use std::rc::Rc;

use about_core::agent::{Crew, Effort, Engine, Mode, Offer, Tuning};
use gpui_kit::component::radio::{Radio, RadioGroup};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glyph, emblem};
use crate::theme;

const FEW: usize = 5;

pub type Change = Rc<dyn Fn(Tuning, &mut Window, &mut App)>;

pub fn tuner(crew: &Crew, tuning: &Tuning, change: Change) -> Div {
    let offer = &crew.named(&tuning.agent).offer();
    let efforts = offer.efforts.clone();
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(agents(crew, tuning, change.clone()))
        .child(part("Modelo").child(models(offer, tuning, change.clone())))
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

fn agents(crew: &Crew, tuning: &Tuning, change: Change) -> Div {
    let chips = crew.all().map(|agent| {
        let face = agent.face();
        let skin = theme::skin(&face);
        let here = face.id == tuning.agent;
        let (crew, tuning, change) = (crew.clone(), tuning.clone(), change.clone());
        div()
            .id(face.id)
            .test_support()
            .flex()
            .items_center()
            .gap_2()
            .h(theme::size(32.))
            .px_3()
            .rounded(px(8.))
            .border_1()
            .cursor_pointer()
            .text_size(theme::size(14.))
            .font_semibold()
            .border_color(rgb(if here {
                skin.tint
            } else {
                theme::palette().line
            }))
            .when(here, |this| this.bg(rgb(skin.wash)))
            .when(!here, |this| {
                this.hover(|style| style.bg(rgb(theme::palette().hover)))
            })
            .child(emblem(&face))
            .child(face.name)
            .on_click(move |_, window, cx| {
                change(crew.swap(&tuning, face.id), window, cx);
            })
    });
    div()
        .flex()
        .flex_wrap()
        .gap_2()
        .children(chips.collect::<Vec<_>>())
}

fn models(offer: &Offer, tuning: &Tuning, change: Change) -> AnyElement {
    let models = offer.models.clone();
    let here = models.iter().position(|model| *model == tuning.model);
    let tuning = tuning.clone();
    let pick = {
        let models = models.clone();
        move |index: usize, window: &mut Window, cx: &mut App| {
            let model = models[index].clone();
            let tuning = tuning.clone();
            change(Tuning { model, ..tuning }, window, cx);
        }
    };
    if models.len() <= FEW {
        let labels = models.iter().map(|model| title(model)).collect();
        return strip("model", labels, here, pick).into_any_element();
    }
    let pick = Rc::new(pick);
    let rows = models.into_iter().enumerate().map(|(index, model)| {
        let (pick, chosen) = (pick.clone(), here == Some(index));
        div()
            .id(("model", index))
            .test_support()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(theme::size(28.))
            .px_2()
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(theme::size(13.))
            .when(chosen, |this| {
                this.bg(rgb(theme::palette().chosen)).font_semibold()
            })
            .hover(|style| style.bg(rgb(theme::palette().hover)))
            .child(div().flex_1().min_w_0().truncate().child(model))
            .when(chosen, |this| {
                this.child(Icon::from(Glyph::Check).size(theme::size(14.)))
            })
            .on_click(move |_, window, cx| pick(index, window, cx))
    });
    div()
        .id("models")
        .flex()
        .flex_col()
        .max_h(theme::size(168.))
        .p_1()
        .overflow_y_scroll()
        .border_1()
        .border_color(rgb(theme::palette().line))
        .rounded(px(8.))
        .children(rows.collect::<Vec<_>>())
        .into_any_element()
}

pub fn summary(engine: &Engine) -> String {
    let level = engine
        .effort
        .map(|level| format!(", {}", effort(level).to_lowercase()))
        .unwrap_or_default();
    format!("{}{level}", title(&engine.model))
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
                    .text_color(rgb(theme::palette().faded))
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

pub fn strip(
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
    let mut letters = model.rsplit('/').next().unwrap_or(model).chars();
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
