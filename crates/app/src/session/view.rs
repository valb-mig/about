use std::rc::Rc;

use about_core::session::{State, Voice};
use gpui_kit::base::input::{Paste, Textarea};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::{CONTEXT, Noted, Sheet, Stop};
use super::topic::blank;
use super::{turn, work};
use crate::theme;
use crate::ui::{self, Change, Detach, Glyph};

const COLUMN: Pixels = px(720.);
const MARGIN: Pixels = px(240.);
const GAP: Pixels = px(48.);
const EDGE: Pixels = px(32.);
const TOP: Pixels = px(32.);
const TIGHT: Pixels = px(600.);

impl Sheet {
    fn item(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content = match index.checked_sub(1) {
            Some(index) => self.topic(index, window, cx),
            None => Some(
                div()
                    .pt_8()
                    .children(self.fault().map(|fault| fault.pb_8()))
                    .children(self.waiting(None, cx).map(|queue| queue.pb_16()))
                    .into_any_element(),
            ),
        };
        div()
            .pl(self.left())
            .child(div().w(self.column()).children(content))
            .into_any_element()
    }

    fn fault(&self) -> Option<Div> {
        let why = self.session.fault().or(self.loss.as_deref())?;
        Some(
            div()
                .text_size(px(14.))
                .text_color(rgb(theme::WORK))
                .child(why.to_owned()),
        )
    }

    fn wide(&self) -> bool {
        self.room.width >= COLUMN + GAP + MARGIN + EDGE * 2.
    }

    pub(super) fn column(&self) -> Pixels {
        COLUMN.min(self.room.width - EDGE * 2.)
    }

    fn tight(&self) -> bool {
        self.column() < TIGHT
    }

    fn left(&self) -> Pixels {
        let content = if self.wide() {
            COLUMN + GAP + MARGIN
        } else {
            self.column()
        };
        (self.room.width - content) / 2.
    }

    fn trace(&self) -> Option<Div> {
        match self.session.state() {
            State::Working(step) => work::trace(step.as_ref()),
            State::Paused => Some(work::line("Pausado")),
            _ => None,
        }
    }

    pub(super) fn activity(&self, cx: &mut Context<Self>) -> Option<Div> {
        let doing = self.trace().or_else(|| self.asking(cx))?;
        let speaking =
            matches!(self.session.turns().last(), Some(turn) if turn.voice == Voice::Agent);
        Some(if speaking {
            div().pt_4().child(doing)
        } else {
            turn::entry(ui::claude()).pt_8().child(doing)
        })
    }

    fn aside(&self, cx: &mut Context<Self>) -> Div {
        let act = |id: &'static str, glyph: Glyph, label: &'static str| {
            let button = Button::new(id).ghost().icon(Icon::from(glyph));
            if self.tight() {
                button.tooltip(label)
            } else {
                button.label(label)
            }
        };
        let stop = act("stop", Glyph::Stop, "Parar")
            .on_click(cx.listener(|sheet, _, _, cx| sheet.stop(cx)));
        let side = div().flex().items_center();
        match self.session.state() {
            State::Idle => side.when(!self.tight(), |this| this.child(note("Ctrl Enter"))),
            State::Working(_) => side
                .child(
                    act("pause", Glyph::Pause, "Pausar")
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.pause(cx))),
                )
                .child(stop),
            State::Paused => side
                .child(
                    act("proceed", Glyph::Play, "Retomar")
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.proceed(cx))),
                )
                .child(stop),
            State::Waiting(_) => side.child(
                Button::new("reveal")
                    .ghost()
                    .label("Ver pedido")
                    .on_click(cx.listener(|sheet, _, _, cx| sheet.reveal(cx))),
            ),
        }
    }

    fn asking(&self, cx: &mut Context<Self>) -> Option<Div> {
        let State::Waiting(ask) = self.session.state() else {
            return None;
        };
        let id = ask.id.clone();
        let reply =
            cx.listener(move |sheet: &mut Self, allow: &bool, _, cx| sheet.answer(&id, *allow, cx));
        Some(work::asking(ask, "ask", reply, cx))
    }

    pub(super) fn waiting(&self, topic: Option<Uuid>, cx: &mut Context<Self>) -> Option<Div> {
        let queue = self.session.queue();
        let mine = queue.iter().filter(|queued| queued.topic == topic);
        let mut texts = mine.map(|queued| queued.text.clone()).collect::<Vec<_>>();
        if topic.is_none() {
            texts.reverse();
        }
        let first = queue.front().is_some_and(|queued| queued.topic == topic);
        (!texts.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .children(texts.into_iter().map(|text| {
                    turn::written(div())
                        .text_color(rgb(theme::FADED))
                        .child(text)
                }))
                .child(if self.session.idle() && first {
                    Button::new("resume")
                        .label("Enviar agora")
                        .on_click(cx.listener(|sheet, _, _, cx| sheet.resume(cx)))
                        .into_any_element()
                } else {
                    note("Vai quando o agente terminar").into_any_element()
                })
        })
    }

    fn compose(&self, width: Pixels, cx: &mut Context<Self>) -> Div {
        let blank = blank(&self.compose, cx);
        let (glyph, tip) = if self.expanded {
            (Glyph::Shrink, "Recolher o campo")
        } else {
            (Glyph::Expand, "Expandir o campo")
        };
        let topics = !self.session.turns().is_empty();
        let author = div()
            .flex()
            .items_center()
            .justify_between()
            .child(ui::user())
            .when(topics, |this| {
                this.child(
                    Button::new("expand")
                        .ghost()
                        .small()
                        .icon(Icon::from(glyph))
                        .tooltip(tip)
                        .on_click(cx.listener(|sheet, _, window, cx| sheet.expand(window, cx))),
                )
            });
        turn::entry(author)
            .child(
                turn::written(div())
                    .w(width)
                    .child(Textarea::new(&self.compose)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_3()
                    .child(self.picker(cx))
                    .child(
                        Button::new("attach")
                            .ghost()
                            .icon(Icon::from(Glyph::Attach))
                            .map(|this| {
                                if self.tight() {
                                    this.tooltip("Anexar")
                                } else {
                                    this.label("Anexar")
                                }
                            })
                            .on_click(cx.listener(|sheet, _, window, cx| sheet.attach(window, cx))),
                    )
                    .when(self.branches(), |this| {
                        this.child(
                            Button::new("branch")
                                .ghost()
                                .icon(Icon::from(Glyph::Branch))
                                .tooltip("Abrir subsessão")
                                .on_click(cx.listener(|sheet, _, _, cx| {
                                    let topic = sheet.topic_now();
                                    cx.emit(Noted::Branch(topic, String::new()))
                                })),
                        )
                    })
                    .when(!self.wide() && self.head().origin.is_none(), |this| {
                        this.child(self.summary(cx))
                    })
                    .child(div().flex_1())
                    .child(self.aside(cx))
                    .child(
                        Button::new("send")
                            .primary()
                            .disabled(blank)
                            .label(match self.session.state() {
                                State::Idle => "Enviar",
                                _ if self.tight() => "Enviar",
                                State::Paused => "Enviar e retomar",
                                _ => "Enviar em seguida",
                            })
                            .on_click(cx.listener(|sheet, _, window, cx| sheet.submit(window, cx))),
                    ),
            )
    }

    fn picker(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let sheet = cx.entity();
        Popover::new("agent")
            .anchor(Anchor::TopLeft)
            .trigger(
                Button::new("agent-button").ghost().ml(px(-12.)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Icon::from(Glyph::Claude)
                                .size(px(16.))
                                .text_color(rgb(theme::CLAUDE)),
                        )
                        .child(ui::summary(&self.tuning))
                        .when(!self.tight(), |this| {
                            this.child(
                                div()
                                    .font_normal()
                                    .text_color(rgb(theme::FADED))
                                    .child(ui::mode(self.tuning.mode)),
                            )
                        }),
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
                    .w(px(372.))
                    .child(ui::claude())
                    .child(ui::tuner(&sheet.agent.offer(), &sheet.tuning, change))
                    .child(note("Vale a partir da próxima mensagem."))
            })
    }

    fn details(&self, cx: &mut Context<Self>) -> Div {
        let sheet = cx.entity();
        let detach: Detach = Rc::new(move |path, cx| {
            sheet.update(cx, |sheet, cx| sheet.detach(path, cx));
        });
        let part = |name: String| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_size(px(17.)).font_semibold().child(name))
        };
        let settled = self.contexts.iter().filter(|context| context.settled());
        let contexts = settled.map(|context| {
            let id = context.id;
            div().min_h(px(28.)).flex().items_center().child(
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
            .child(
                part("Contextos".to_owned())
                    .when(contexts.is_empty(), |this| {
                        this.child(note("Peça ao agente para escrever o primeiro."))
                    })
                    .children(contexts)
                    .when(leftover, |this| {
                        this.child(note("Desligar não apaga o que o agente já leu."))
                    }),
            )
            .when(!self.own().is_empty(), |this| {
                this.child(
                    part("Só desta sessão".to_owned()).children(ui::files(self.own(), &detach)),
                )
            })
            .child(part(format!("{} roda em", self.agent.name())).child(ui::file(&self.folder)))
    }

    fn summary(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let sheet = cx.entity();
        let on = self
            .contexts
            .iter()
            .filter(|item| self.uses(item.id))
            .count();
        let label = match on {
            0 => "Contextos".to_owned(),
            _ => format!("Contextos {on}"),
        };
        Popover::new("details")
            .anchor(Anchor::TopLeft)
            .trigger(Button::new("details-button").ghost().label(label))
            .content(move |_, _, cx| sheet.update(cx, |sheet, cx| sheet.details(cx)))
    }

    fn typed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let answers = self.answers.values().map(|answer| &answer.input);
        let writing = answers
            .chain([&self.compose])
            .any(|input| input.focus_handle(cx).is_focused(window));
        if writing || stroke.modifiers.control || stroke.modifiers.alt || stroke.modifiers.platform
        {
            return;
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
        let (left, column) = (self.left(), self.column());
        let resting = self.resting();
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|sheet, _: &Stop, _, cx| sheet.stop(cx)))
            .on_action(cx.listener(|sheet, _: &Paste, window, cx| sheet.paste(window, cx)))
            .on_key_down(cx.listener(Self::typed))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex_none()
                    .pl(left)
                    .pt(TOP)
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(if resting { theme::PAPER } else { theme::LINE }))
                    .child(div().w(column).child(self.compose(column, cx))),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(list(self.scroll.clone(), cx.processor(Self::item)).size_full())
                    .vertical_scrollbar(&self.scroll),
            )
            .when(self.wide(), |this| {
                this.child(
                    self.details(cx)
                        .absolute()
                        .top(TOP)
                        .left(left + COLUMN + GAP)
                        .pt_1(),
                )
            })
    }
}

pub fn note(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(theme::FADED))
        .child(text.into())
}
