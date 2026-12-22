use std::rc::Rc;

use about_core::session::{State, Voice};
use gpui_kit::base::input::{Paste, Textarea};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::{CONTEXT, Sheet, Stop};
use super::{turn, work};
use crate::theme;
use crate::ui::{self, Change, Detach, Glyph, ago};

const COLUMN: Pixels = px(720.);
const MARGIN: Pixels = px(240.);
const GAP: Pixels = px(48.);
const EDGE: Pixels = px(32.);
const GUTTER: Pixels = px(24.);
const TOP: Pixels = px(32.);

impl Sheet {
    fn trade(&self, index: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let trade = self.trades.iter().rev().nth(index)?;
        let start = trade.start;
        let newest = index == 0;
        if !newest && !self.unfolded.contains(&start) {
            return Some(self.folded(start, cx).into_any_element());
        }
        let entries = trade.clone().map(|index| {
            let turn = &self.session.turns()[index];
            let body = match &self.replies[index] {
                Some(reply) => turn::agent(reply).pt_8(),
                None => turn::user(index, &turn.text),
            };
            turn::menu(index, body, &turn.text)
        });
        let activity = newest.then(|| self.activity(cx)).flatten();
        Some(
            div()
                .relative()
                .pb_12()
                .when(!newest, |this| {
                    this.pt_6().child(
                        arrow(Glyph::Down, px(30.))
                            .id(("fold", start))
                            .cursor_pointer()
                            .on_click(cx.listener(move |sheet, _, _, cx| sheet.flip(start, cx)))
                            .test_support(),
                    )
                })
                .children(entries)
                .children(activity)
                .into_any_element(),
        )
    }

    fn folded(&self, start: usize, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let turn = &self.session.turns()[start];
        let line = turn.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let row = div()
            .relative()
            .flex()
            .items_center()
            .gap_4()
            .h(px(40.))
            .child(arrow(Glyph::Right, px(12.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(16.))
                    .font_medium()
                    .child(line),
            )
            .child(note(ago(turn.at)).flex_none());
        div()
            .id(("trade", start))
            .ml(-GUTTER)
            .pl(GUTTER)
            .test_support()
            .cursor_pointer()
            .text_color(rgb(theme::GRAPHITE))
            .hover(|style| style.text_color(rgb(theme::PENCIL)))
            .on_click(cx.listener(move |sheet, _, _, cx| sheet.flip(start, cx)))
            .child(turn::menu(start, row, &turn.text))
    }

    fn item(&mut self, index: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let content = match index.checked_sub(1) {
            Some(index) => self.trade(index, cx),
            None => Some(
                div()
                    .pt_8()
                    .children(self.fault().map(|fault| fault.pb_8()))
                    .children(self.waiting(cx).map(|queue| queue.pb_16()))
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

    fn column(&self) -> Pixels {
        COLUMN.min(self.room.width - EDGE * 2.)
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

    fn activity(&self, cx: &mut Context<Self>) -> Option<Div> {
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
            Button::new(id).ghost().icon(Icon::from(glyph)).label(label)
        };
        let stop = act("stop", Glyph::Stop, "Parar")
            .on_click(cx.listener(|sheet, _, _, cx| sheet.stop(cx)));
        let side = div().flex().items_center();
        match self.session.state() {
            State::Idle => side.child(note("Ctrl Enter")),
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
        let (yes, no) = (ask.id.clone(), ask.id.clone());
        let (allow, deny) = work::replies(&ask.step);
        let buttons = div()
            .flex()
            .gap_2()
            .child(
                Button::new("allow")
                    .primary()
                    .label(allow)
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.answer(&yes, true, cx))),
            )
            .child(
                Button::new("deny")
                    .ghost()
                    .label(deny)
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.answer(&no, false, cx))),
            );
        Some(work::ask(ask, cx).child(buttons))
    }

    fn waiting(&self, cx: &mut Context<Self>) -> Option<Div> {
        let count = self.session.queue().count();
        (count > 0).then(|| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_2()
                .children(self.session.queue().rev().map(|text| {
                    turn::written(div())
                        .text_color(rgb(theme::FADED))
                        .child(text.to_owned())
                }))
                .child(if self.session.idle() {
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
        let blank = self.compose.read(cx).value().trim().is_empty();
        turn::entry(ui::user())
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
                            .label("Anexar")
                            .on_click(cx.listener(|sheet, _, window, cx| sheet.attach(window, cx))),
                    )
                    .child(div().flex_1())
                    .child(self.aside(cx))
                    .child(
                        Button::new("send")
                            .primary()
                            .disabled(blank)
                            .label(match self.session.state() {
                                State::Idle => "Enviar",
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
                        .child(
                            div()
                                .font_normal()
                                .text_color(rgb(theme::FADED))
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
                    .w(px(372.))
                    .child(ui::claude())
                    .child(ui::tuner(&sheet.agent.offer(), &sheet.tuning, change))
                    .child(note("Vale a partir da próxima mensagem."))
            })
    }

    fn margin(&self, left: Pixels, cx: &mut Context<Self>) -> Div {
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
        div()
            .absolute()
            .top(TOP)
            .left(left)
            .flex()
            .flex_col()
            .gap_6()
            .w(MARGIN)
            .pt_1()
            .child(part(format!("{} roda em", self.agent.name())).child(ui::file(&self.folder)))
            .when(!self.own().is_empty(), |this| {
                this.child(
                    part("Só desta sessão".to_owned()).children(ui::files(self.own(), &detach)),
                )
            })
    }

    fn typed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let writing = self.compose.focus_handle(cx).is_focused(window);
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
                this.child(self.margin(left + COLUMN + GAP, cx))
            })
    }
}

fn arrow(glyph: Glyph, top: Pixels) -> Div {
    div()
        .absolute()
        .top(top)
        .left(-GUTTER)
        .size(px(16.))
        .text_color(rgb(theme::FADED))
        .child(Icon::from(glyph).size(px(16.)))
}

fn note(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .text_color(rgb(theme::FADED))
        .child(text.into())
}
