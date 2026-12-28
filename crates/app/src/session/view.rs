use std::path::PathBuf;
use std::rc::Rc;

use about_core::agent::Mode;
use about_core::session::{State, Voice};
use gpui_kit::base::input::{Enter, MoveDown, MoveUp, Paste, Textarea, TextareaState};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::progress::ProgressCircle;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::{CONTEXT, NEWEST, Noted, REST, Sheet, Stop};
use super::tools::header;
use super::topic::blank;
use super::{turn, work};
use crate::theme;
use crate::ui::{self, Change, Detach, Farewell, Files, Glyph, Key, Look, Take};

const COLUMN: Pixels = px(720.);
const WIDEST: Pixels = px(960.);
const MARGIN: Pixels = px(240.);
const GAP: Pixels = px(48.);
const FULL: Pixels = px(1256.);
const EDGE: Pixels = px(32.);
const TOP: Pixels = px(32.);
const INDEX: Pixels = px(200.);
const STATUS: Rems = theme::size(36.);
pub const SHARED: &str =
    "Será removido de todas as sessões desta thread. O original não será apagado do computador.";
const OWN: &str = "Será removido desta sessão. O original não será apagado do computador.";
const CITED: &str = "Será removido só desta lista. A conversa não muda, e o original não será apagado do computador.";
const HOME: &str = "Esta sessão está na sua Home";
const FILLED: &str = "O agente não responde mais aqui. A nova sessão começa com o texto recente desta, os mesmos arquivos e contextos.";
const TUNER: f32 = 372.;
const TIGHT: Pixels = px(600.);
const STOP: [Key; 1] = [Key::Esc];
pub const SEND: [Key; 2] = [Key::Ctrl, Key::Enter];

impl Sheet {
    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content = match index {
            NEWEST => self.topic(window, cx),
            REST => Some(div().h(self.room.height / 2.).into_any_element()),
            _ => Some(
                div()
                    .pt_8()
                    .children(self.fault().map(|fault| fault.pb_8()))
                    .into_any_element(),
            ),
        };
        div()
            .pl(self.left())
            .on_scroll(cx.listener(|sheet, event, _, cx| sheet.wheel(event, cx)))
            .child(div().w(self.column()).children(content))
            .into_any_element()
    }

    fn fault(&self) -> Option<Div> {
        let fault = self.session.fault().filter(|_| !self.head().load.full);
        let why = fault.or(self.loss.as_deref())?;
        Some(
            div()
                .text_size(theme::size(14.))
                .text_color(rgb(theme::palette().work))
                .child(why.to_owned()),
        )
    }

    fn navigable(&self) -> bool {
        self.started() && (self.head().origin.is_none() || self.topics.len() > 1)
    }

    pub fn indexed(&self) -> bool {
        self.room.width >= FULL + EDGE * 2.
    }

    fn wide(&self) -> bool {
        self.room.width >= COLUMN + GAP + MARGIN + EDGE * 2.
    }

    pub(super) fn column(&self) -> Pixels {
        WIDEST.min(self.room.width - EDGE * 2. - self.before() - self.after())
    }

    fn tight(&self) -> bool {
        self.column() < TIGHT
    }

    fn before(&self) -> Pixels {
        if self.indexed() {
            INDEX + GAP
        } else {
            Pixels::ZERO
        }
    }

    fn after(&self) -> Pixels {
        if self.wide() {
            GAP + MARGIN
        } else {
            Pixels::ZERO
        }
    }

    fn left(&self) -> Pixels {
        let before = self.before();
        before + (self.room.width - before - self.column() - self.after()) / 2.
    }

    fn doing(&self, cx: &mut Context<Self>) -> Option<Div> {
        let act = |id: &'static str, glyph: Glyph| {
            Button::new(id).ghost().small().icon(Icon::from(glyph))
        };
        let line = |id: String, text: AnyElement| {
            div().flex().items_center().gap_2().child(ui::enter(
                SharedString::from(id),
                point(px(0.), px(4.)),
                work::line(text).flex_1().min_w_0(),
            ))
        };
        let stop = act("stop", Glyph::Stop).on_click(cx.listener(|sheet, _, _, cx| sheet.stop(cx)));
        let stop = ui::hinted("stop-hint", stop, "Parar", &STOP);
        match self.session.state() {
            State::Working(step) => Some({
                let text = work::doing(step.as_ref());
                line(format!("doing-{text}"), ui::ripple(text).into_any_element())
                    .child(
                        act("pause", Glyph::Pause)
                            .tooltip("Pausar")
                            .on_click(cx.listener(|sheet, _, _, cx| sheet.pause(cx))),
                    )
                    .child(stop)
            }),
            State::Paused => Some(
                line("paused".to_owned(), "Pausado".into_any_element())
                    .child(
                        act("proceed", Glyph::Play)
                            .tooltip("Retomar")
                            .on_click(cx.listener(|sheet, _, _, cx| sheet.proceed(cx))),
                    )
                    .child(stop),
            ),
            _ => None,
        }
    }

    pub(super) fn interrupted(&self, topic: Uuid, cx: &mut Context<Self>) -> Option<Div> {
        let act = |id: &'static str, glyph: Glyph, tip: &'static str| {
            let button = Button::new(id).ghost().small().icon(Icon::from(glyph));
            button.tooltip(tip)
        };
        self.session.left(topic).then(|| {
            div()
                .pt_8()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    work::line("Interrompido antes de terminar")
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    act("retake", Glyph::Play, "Retomar")
                        .on_click(cx.listener(move |sheet, _, _, cx| sheet.retake(topic, cx))),
                )
                .child(
                    act("dismiss", Glyph::Close, "Dispensar")
                        .on_click(cx.listener(move |sheet, _, _, cx| sheet.dismiss(topic, cx))),
                )
        })
    }

    pub(super) fn crowded(&self, cx: &mut Context<Self>) -> Option<Div> {
        (self.head().load.full && self.session.idle()).then(|| {
            let pending = match self.unanswered() {
                "" => "",
                _ => " Sua última mensagem vai junto, pronta para enviar.",
            };
            caution("Esta conversa encheu", format!("{FILLED}{pending}"))
                .child(div().flex().child(Self::migration(cx).primary()))
        })
    }

    fn migration(cx: &mut Context<Self>) -> Button {
        Button::new("migrate")
            .label("Continuar em outra sessão")
            .on_click(cx.listener(|_, _, _, cx| cx.emit(Noted::Migrate)))
    }

    fn meter(&self, cx: &mut Context<Self>) -> Option<Div> {
        let load = self.head().load;
        let share = load.share()?;
        let (ring, text) = match load.high() {
            true => (theme::palette().work, theme::palette().work),
            false => (theme::palette().graphite, theme::palette().faded),
        };
        let label = match load.full {
            true => "Cheia".to_owned(),
            false => format!("{share}%"),
        };
        let early = load.high() && !load.full && self.session.idle();
        Some(
            div()
                .flex()
                .items_center()
                .gap_3()
                .when(early, |this| {
                    this.child(Self::migration(cx).ghost().small())
                })
                .child(
                    div()
                        .id("load")
                        .test_support()
                        .flex()
                        .items_center()
                        .gap_2()
                        .tooltip(|window, cx| {
                            Tooltip::new("Contexto usado nesta conversa").build(window, cx)
                        })
                        .child(
                            ProgressCircle::new("ring")
                                .value(share as f32)
                                .color(rgb(ring)),
                        )
                        .child(note(label).text_color(rgb(text))),
                ),
        )
    }

    pub(super) fn activity(&self, cx: &mut Context<Self>) -> Option<Div> {
        let doing = self.doing(cx).or_else(|| self.asking(cx))?;
        let speaking =
            matches!(self.session.turns().last(), Some(turn) if turn.voice == Voice::Agent);
        Some(if speaking {
            div().pt_4().child(doing)
        } else {
            turn::entry(header(
                ui::agent(&self.face(self.session.agent()), self.session.engine()),
                self.session.tools(),
                None,
            ))
            .pt_8()
            .child(doing)
        })
    }

    fn asking(&self, cx: &mut Context<Self>) -> Option<Div> {
        let State::Waiting(ask) = self.session.state() else {
            return None;
        };
        let id = ask.id.clone();
        let reply =
            cx.listener(move |sheet: &mut Self, allow: &bool, _, cx| sheet.answer(&id, *allow, cx));
        Some(work::asking(ask, "ask", self.sight(ask), reply))
    }

    pub(super) fn waiting(
        &self,
        topic: Uuid,
        from: Point<Pixels>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let held = self.session.held().filter(|_| self.session.free());
        let queue = self.session.queue().iter().enumerate();
        let mine = queue.filter(|(_, queued)| queued.topic == topic);
        let texts = mine.map(|(place, queued)| (place, queued.text.clone()));
        let texts = texts.collect::<Vec<_>>();
        (!texts.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .children(texts.into_iter().enumerate().map(|(index, (place, text))| {
                    let pictures = self.preview("queued", &self.cited(&text), cx);
                    div()
                        .id(("waiting", index))
                        .test_support()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_start()
                                .gap_2()
                                .child(if held == Some(place) {
                                    let sent = turn::written(div()).flex_1().min_w_0();
                                    ui::travel(("sent", index), from, sent.child(text))
                                } else {
                                    turn::written(div())
                                        .flex_1()
                                        .min_w_0()
                                        .text_color(rgb(theme::palette().faded))
                                        .child(text)
                                        .into_any_element()
                                })
                                .child(
                                    Button::new(("withdraw", index))
                                        .ghost()
                                        .small()
                                        .icon(Icon::from(Glyph::Close))
                                        .tooltip("Cancelar envio")
                                        .on_click(cx.listener(move |sheet, _, window, cx| {
                                            sheet.withdraw(place, window, cx)
                                        })),
                                ),
                        )
                        .children(pictures)
                }))
                .child(if self.session.holding(topic) {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(ui::keys(&STOP))
                        .child(note("Cancelar envio"))
                        .into_any_element()
                } else if self.session.idle() {
                    Button::new("resume")
                        .label("Enviar agora")
                        .on_click(cx.listener(move |sheet, _, _, cx| sheet.resume(topic, cx)))
                        .into_any_element()
                } else {
                    note("Vai quando o agente terminar").into_any_element()
                })
        })
    }

    pub(super) fn preview(
        &self,
        scope: &'static str,
        pictures: &[PathBuf],
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let files = Files::new(scope, pictures, self.looker(cx));
        (!pictures.is_empty()).then(|| files.preview())
    }

    fn taker(&self, cx: &mut Context<Self>) -> Take {
        let sheet = cx.entity();
        Rc::new(move |paths, cx| {
            sheet.update(cx, |sheet, cx| sheet.take(paths, cx));
        })
    }

    fn alert(&self, cx: &mut Context<Self>) -> Div {
        let take = self.taker(cx);
        let risk = format!(
            "Sem uma pasta anexada, o agente trabalha direto nela. Em \"{}\", ele lê arquivos e roda comandos sem perguntar.",
            ui::mode(Mode::Auto)
        );
        caution(HOME, risk).child(
            div()
                .flex()
                .gap_2()
                .child(
                    Button::new("settle-folder")
                        .primary()
                        .label("Anexar pasta")
                        .on_click(move |_, _, cx| ui::pick(true, take.clone(), cx)),
                )
                .child(
                    Button::new("accept-home")
                        .ghost()
                        .label("Fechar")
                        .on_click(cx.listener(|sheet, _, window, cx| sheet.accept(window, cx))),
                ),
        )
    }

    fn writing(&self, width: Pixels, cx: &mut Context<Self>) -> Div {
        let blank = blank(&self.compose, cx);
        let text = self.compose.read(cx).value();
        let cited = self.cited(&text);
        let preview = self.preview("draft-picture", &cited, cx);
        let own = self.own().iter().filter(|path| !cited.contains(path));
        let own = own.cloned().collect::<Vec<_>>();
        let take = self.taker(cx);
        turn::entry(ui::user())
            .child(
                turn::written(div())
                    .w(width)
                    .child(ui::field(&self.compose, Textarea::new(&self.compose))),
            )
            .children(preview)
            .when(!self.wide() && !own.is_empty(), |this| {
                let strip = Files::new("strip", &own, self.looker(cx));
                this.child(
                    strip
                        .detach(self.detacher(cx), &own, Rc::new(|_| OWN))
                        .strip(),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_3()
                    .child(div().ml(px(-10.)).child(ui::attach(self.tight(), take)))
                    .when(!self.wide() && self.head().origin.is_none(), |this| {
                        this.child(self.summary(cx))
                    })
                    .child(div().flex_1())
                    .child({
                        let send = Button::new("send")
                            .primary()
                            .disabled(blank)
                            .label(match self.session.state() {
                                State::Idle | State::Paused => "Enviar",
                                _ if self.tight() => "Enviar",
                                _ => "Enviar em seguida",
                            })
                            .on_click(cx.listener(|sheet, _, window, cx| sheet.submit(window, cx)));
                        if self.tight() {
                            send
                        } else {
                            ui::keyed(send, &SEND)
                        }
                    }),
            )
    }

    fn picker(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let sheet = cx.entity();
        Popover::new("agent")
            .anchor(Anchor::BottomLeft)
            .trigger(
                Button::new("agent-button").ghost().small().child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(ui::emblem(&self.agent().face()))
                        .child(ui::summary(&self.tuning.engine()))
                        .child(
                            div()
                                .font_normal()
                                .text_color(rgb(theme::palette().faded))
                                .child(ui::mode(self.tuning.mode)),
                        ),
                ),
            )
            .content(move |_, _, cx| {
                let owner = sheet.clone();
                let change: Change = Rc::new(move |tuning, _, cx| {
                    owner.update(cx, |sheet, cx| sheet.tune(tuning, cx));
                });
                let sheet = sheet.read(cx);
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .w(theme::pixels(TUNER, cx).min(sheet.room.width - EDGE))
                    .child(ui::tuner(&sheet.crew, &sheet.tuning, change))
                    .child(note("Vale a partir da próxima mensagem."))
            })
    }

    pub(super) fn looker(&self, cx: &mut Context<Self>) -> Look {
        let sheet = cx.entity();
        Rc::new(move |images, index, _, cx| {
            sheet.update(cx, |_, cx| cx.emit(Noted::Look(images, index)));
        })
    }

    fn farewell(&self) -> Farewell {
        let own = self.own().to_vec();
        Rc::new(move |path| {
            if own.iter().any(|item| item == path) {
                OWN
            } else {
                CITED
            }
        })
    }

    fn detacher(&self, cx: &mut Context<Self>) -> Detach {
        let sheet = cx.entity();
        Rc::new(move |path, cx| {
            sheet.update(cx, |sheet, cx| sheet.detach(path, cx));
        })
    }

    fn details(&self, cx: &mut Context<Self>) -> Div {
        let (detach, around, mine) = (self.detacher(cx), self.around(), self.mine());
        let part = |name: String| {
            div().flex().flex_col().gap_1().child(
                div()
                    .text_size(theme::size(17.))
                    .font_semibold()
                    .child(name),
            )
        };
        let settled = self.contexts.iter().filter(|context| context.settled());
        let contexts = settled.map(|context| {
            let id = context.id;
            div().min_h(theme::size(28.)).flex().items_center().child(
                Checkbox::new(ElementId::Uuid(id))
                    .label(context.name.clone())
                    .checked(self.uses(id))
                    .on_change(
                        cx.listener(move |sheet, on: &bool, _, cx| sheet.toggle(id, *on, cx)),
                    ),
            )
        });
        let contexts = contexts.collect::<Vec<_>>();
        let leftover = self.head().known.iter().any(|known| !self.uses(known.id));
        div()
            .flex()
            .flex_col()
            .gap_6()
            .w(MARGIN)
            .when(!contexts.is_empty(), |this| {
                this.child(
                    part("Contextos".to_owned())
                        .children(contexts)
                        .when(leftover, |this| {
                            this.child(note("Desligar não apaga o que o agente já leu."))
                        }),
                )
            })
            .when(!mine.is_empty(), |this| {
                let own = Files::new("own", &mine, self.looker(cx)).detach(
                    detach,
                    &mine,
                    self.farewell(),
                );
                this.child(part("Sessão".to_owned()).child(own.groups(MARGIN)))
            })
            .when(!around.is_empty(), |this| {
                let sheet = cx.entity();
                let detach: Detach = Rc::new(move |path, cx| {
                    let path = path.to_owned();
                    sheet.update(cx, |_, cx| cx.emit(Noted::Detach(path)));
                });
                let shared = Files::new("shared", &around, self.looker(cx));
                let shared = shared.detach(detach, self.shared(), Rc::new(|_| SHARED));
                this.child(part("Arquivos".to_owned()).child(shared.groups(MARGIN)))
            })
    }

    fn summary(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let sheet = cx.entity();
        let on = self
            .contexts
            .iter()
            .filter(|item| self.uses(item.id))
            .count();
        let label = match on {
            0 if !self.contexts.iter().any(|item| item.settled()) => "Arquivos".to_owned(),
            0 => "Contextos".to_owned(),
            _ => format!("Contextos {on}"),
        };
        Popover::new("details")
            .anchor(Anchor::TopLeft)
            .trigger(Button::new("details-button").ghost().label(label))
            .content(move |_, _, cx| sheet.update(cx, |sheet, cx| sheet.details(cx)))
    }

    fn writing_in(&self, window: &Window, cx: &App) -> Option<&Entity<TextareaState>> {
        let answers = self.answers.values().map(|answer| &answer.input);
        answers
            .chain([&self.compose])
            .find(|input| input.focus_handle(cx).is_focused(window))
    }

    fn vacant(&self, window: &Window, cx: &App) -> bool {
        self.writing_in(window, cx)
            .is_some_and(|input| input.read(cx).value().is_empty())
    }

    fn typed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        if self.writing_in(window, cx).is_some()
            || stroke.modifiers.control
            || stroke.modifiers.alt
            || stroke.modifiers.platform
        {
            return;
        }
        let plain = !stroke.modifiers.shift && !window.default_prevented();
        let used = match stroke.key.as_str() {
            "enter" if plain => self.consent(cx),
            "up" if plain => self.nudge(-1., cx),
            "down" if plain => self.nudge(1., cx),
            _ => false,
        };
        if used {
            return cx.stop_propagation();
        }
        let Some(text) = stroke.key_char.as_ref() else {
            return;
        };
        if text.chars().all(char::is_alphanumeric) {
            self.insert(text, window, cx);
            cx.stop_propagation();
        }
    }
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.revealing) {
            cx.on_next_frame(window, |sheet, _, cx| sheet.reveal(cx));
        }
        self.sight.set(None);
        self.glide(window, cx);
        let (left, column) = (self.left(), self.column());
        div()
            .image_cache(retain_all("pictures"))
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|sheet, _: &Stop, window, cx| sheet.escape(window, cx)))
            .capture_action(cx.listener(|sheet, _: &Paste, window, cx| {
                if sheet.paste_files(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .drag_over::<ExternalPaths>(|style, _, _, _| {
                style.bg(rgb(theme::palette().pencil_wash))
            })
            .on_drop(cx.listener(|sheet, paths: &ExternalPaths, window, cx| {
                sheet.bring(paths.paths().to_vec(), window, cx)
            }))
            .on_action(cx.listener(|sheet, _: &Paste, window, cx| sheet.paste(window, cx)))
            .capture_action(cx.listener(|sheet, enter: &Enter, window, cx| {
                let plain = !enter.secondary && !enter.shift;
                if plain && sheet.vacant(window, cx) && sheet.consent(cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|sheet, _: &MoveUp, window, cx| {
                if sheet.vacant(window, cx) && sheet.nudge(-1., cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|sheet, _: &MoveDown, window, cx| {
                if sheet.vacant(window, cx) && sheet.nudge(1., cx) {
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(Self::typed))
            .capture_key_up(cx.listener(|sheet, _: &KeyUpEvent, _, _| sheet.pressed = false))
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .when(self.warning(), |this| {
                        let alert = div().w(column).child(self.alert(cx));
                        this.child(div().flex_none().pl(left).pt(TOP).child(alert))
                    })
                    .when(self.composing(), |this| {
                        this.child(div().flex_none().pl(left).pt(TOP).child(ui::rise(
                            "writing",
                            div().w(column).pb_2().child(self.writing(column, cx)),
                        )))
                    })
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .child(list(self.scroll.clone(), cx.processor(Self::item)).size_full())
                            .child(ui::selection())
                            .vertical_scrollbar(&self.scroll),
                    )
                    .when(self.indexed() && self.started(), |this| {
                        this.child(
                            ui::margin("index", EDGE, INDEX)
                                .child(self.index_column(cx).pt(TOP + px(4.)).pb_8()),
                        )
                    })
                    .when(!self.indexed() && self.navigable(), |this| {
                        this.child(self.rail(left, cx))
                    })
                    .when(self.wide(), |this| {
                        this.child(
                            ui::margin("margin", left + column + GAP, MARGIN)
                                .child(self.details(cx).pt(TOP + px(4.)).pb_8()),
                        )
                    }),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .h(STATUS)
                    .px_3()
                    .border_t_1()
                    .border_color(rgb(theme::palette().line))
                    .child(self.picker(cx))
                    .child(div().flex_1())
                    .children(self.meter(cx)),
            )
    }
}

fn caution(title: &'static str, text: String) -> Div {
    ui::card(title)
        .border_color(rgb(theme::palette().work))
        .child(note(text))
}

pub fn note(text: impl IntoElement) -> Div {
    div()
        .text_size(theme::size(13.))
        .text_color(rgb(theme::palette().faded))
        .child(text)
}
