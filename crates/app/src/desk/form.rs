use std::rc::Rc;

use about_core::agent::Crew;
use about_core::profile::Profile;
use about_core::tone::Tone;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{Disableable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme;
use crate::ui::{self, Change};

const WIDTH: Pixels = px(656.);
const EDGE: Pixels = px(32.);

pub enum Verdict {
    Tone(Tone),
    Glass(u8),
    Save(Profile),
    Cancel,
    Discard,
}

impl EventEmitter<Verdict> for Form {}

pub struct Form {
    profile: Profile,
    crew: Crew,
    fresh: bool,
    spare: bool,
    name: Entity<InputState>,
    manner: Entity<TextareaState>,
    glass: Entity<SliderState>,
    _heard: [Subscription; 2],
}

impl Form {
    pub fn new(
        profile: Profile,
        crew: Crew,
        fresh: bool,
        spare: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let name = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Design")
                .default_value(profile.name.clone())
        });
        let manner = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(6, 16)
                .placeholder(
                    "Fale de arquitetura antes de código. Vá direto, sem explicar o básico.",
                )
                .default_value(profile.manner.clone())
        });
        name.update(cx, |name, cx| name.focus(window, cx));
        let typing = cx.subscribe(&name, |form, _, event, cx| match event {
            InputEvent::PressEnter { .. } => form.save(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        });
        let clear = theme::glass(cx);
        let glass = cx.new(|_| {
            SliderState::new()
                .max(theme::CLEAREST.into())
                .step(1.)
                .default_value(f32::from(clear))
        });
        let sliding = cx.subscribe(&glass, |_, _, event, cx| match event {
            SliderEvent::Change(value) => theme::glaze(value.end() as u8, cx),
            SliderEvent::Release(value) => cx.emit(Verdict::Glass(value.end() as u8)),
        });
        Self {
            profile,
            crew,
            fresh,
            spare,
            name,
            manner,
            glass,
            _heard: [typing, sliding],
        }
    }

    pub fn title(&self) -> &str {
        if self.fresh {
            "Novo perfil"
        } else {
            &self.profile.name
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() {
            return;
        }
        let manner = self.manner.read(cx).value().trim().to_owned();
        cx.emit(Verdict::Save(Profile {
            name,
            manner,
            ..self.profile.clone()
        }));
    }

    fn tints(&self, cx: &mut Context<Self>) -> Div {
        let chosen = self.profile.tint;
        let tints = &theme::palette().tints;
        div()
            .flex()
            .gap_2()
            .children(tints.iter().enumerate().map(|(index, color)| {
                div()
                    .id(("tint", index))
                    .p(px(3.))
                    .rounded(px(8.))
                    .border_2()
                    .border_color(rgb(if index == chosen {
                        *color
                    } else {
                        theme::palette().paper
                    }))
                    .cursor_pointer()
                    .child(div().size(px(20.)).rounded(px(4.)).bg(rgb(*color)))
                    .on_click(cx.listener(move |form, _, _, cx| {
                        form.profile.tint = index;
                        cx.notify();
                    }))
            }))
    }

    fn tones(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let form = cx.entity();
        let here = theme::tone(cx);
        ui::strip(
            "tone",
            Tone::ALL.map(|tone| label(tone).into()).to_vec(),
            Tone::ALL.iter().position(|tone| *tone == here),
            move |index, _, cx| {
                form.update(cx, |_, cx| cx.emit(Verdict::Tone(Tone::ALL[index])));
            },
        )
    }

    fn haze(&self, cx: &App) -> Div {
        div()
            .flex()
            .items_center()
            .gap_4()
            .max_w(theme::size(372.))
            .child(
                Slider::new(&self.glass)
                    .accessibility_label("Transparência da lateral")
                    .flex_1(),
            )
            .child(
                div()
                    .w(theme::size(36.))
                    .text_size(theme::size(13.))
                    .text_color(rgb(theme::palette().graphite))
                    .child(format!("{}%", theme::glass(cx))),
            )
    }
}

impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let blank = self.name.read(cx).value().trim().is_empty();
        let tuning = self.crew.fit(self.profile.tuning.as_ref());
        let rules = self.crew.named(&tuning.agent).offer().rules;
        let form = cx.entity();
        let change: Change = Rc::new(move |tuning, _, cx| {
            form.update(cx, |form, cx| {
                form.profile.tuning = Some(tuning);
                cx.notify();
            });
        });
        let bar = div()
            .flex()
            .gap_2()
            .when(!self.fresh && self.spare, |this| {
                this.child(
                    Button::new("discard")
                        .ghost()
                        .label("Remover perfil")
                        .on_click(cx.listener(|form, _, window, cx| {
                            let title = format!("Remover \"{}\"?", form.profile.name);
                            let form = cx.entity();
                            let act = move |_: &mut Window, cx: &mut App| {
                                form.update(cx, |_, cx| cx.emit(Verdict::Discard));
                            };
                            let text =
                                "Todas as threads e sessões deste perfil também serão removidas.";
                            ui::confirm(title, text, act, window, cx);
                        })),
                )
            })
            .child(div().flex_1())
            .child(
                Button::new("cancel")
                    .label("Cancelar")
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Verdict::Cancel))),
            )
            .child(
                Button::new("save")
                    .primary()
                    .disabled(blank)
                    .label(if self.fresh { "Criar perfil" } else { "Salvar" })
                    .on_click(cx.listener(|form, _, _, cx| form.save(cx))),
            )
            .w_full()
            .max_w(WIDTH + EDGE * 2.)
            .mx_auto()
            .px(EDGE)
            .py_3();
        let body = div().id("form").size_full().overflow_y_scrollbar().child(
            div()
                .flex()
                .flex_col()
                .gap_8()
                .w_full()
                .max_w(WIDTH + EDGE * 2.)
                .mx_auto()
                .p(EDGE)
                .child(
                    div()
                        .text_size(theme::size(30.))
                        .line_height(theme::size(36.))
                        .font_bold()
                        .child(self.title().to_owned()),
                )
                .child(field("Nome do perfil", None).child(ui::field(&self.name, Input::new(&self.name).context_menu(|menu, _, _| menu))))
                .child(field("Cor", None).child(self.tints(cx)))
                .child(
                    field("Tema", Some("Muda na hora e vale para o app todo, em qualquer perfil."))
                        .child(div().max_w(theme::size(372.)).child(self.tones(cx))),
                )
                .child(
                    field("Transparência da lateral", Some("Quanto o fundo aparece por ela. No zero, fica lisa."))
                        .child(self.haze(cx)),
                )
                .child(
                    field(
                        "Agente padrão",
                        Some("Como as sessões novas começam. Dá para mudar em cada uma."),
                    )
                    .child(ui::tuner(&self.crew, &tuning, change).max_w(theme::size(372.))),
                )
                .child(
                    field(
                        "Como o agente deve responder",
                        Some("Toda sessão deste perfil lê isto. Mudanças valem para sessões novas."),
                    )
                    .child(ui::field(&self.manner, Textarea::new(&self.manner).context_menu(|menu, _, _| menu))),
                )
                .when(rules, |this| {
                    this.child(
                        field(
                            "Regras globais",
                            Some("As instruções, skills, hooks e servidores MCP que o agente já usa fora do about."),
                        )
                        .child(
                            Switch::new("inherit")
                                .checked(self.profile.inherit)
                                .label("Usar as minhas regras globais")
                                .on_change(cx.listener(|form, on: &bool, _, cx| {
                                    form.profile.inherit = *on;
                                    cx.notify();
                                })),
                        ),
                    )
                }),
        );
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(div().flex_1().min_h_0().child(body))
            .child(bar)
    }
}

fn label(tone: Tone) -> &'static str {
    match tone {
        Tone::System => "Sistema",
        Tone::Light => "Claro",
        Tone::Dark => "Escuro",
    }
}

fn field(name: &'static str, help: Option<&'static str>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_size(theme::size(14.))
                .font_semibold()
                .child(name),
        )
        .children(help.map(|help| {
            div()
                .text_size(theme::size(13.))
                .text_color(rgb(theme::palette().faded))
                .child(help)
        }))
}
