use std::cell::Cell;
use std::rc::Rc;

use about_core::session::{State, Topic};
use gpui_kit::base::ElementExt as _;
use gpui_kit::base::input::Textarea;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::field::Field;
use super::sheet::{NEWEST, Noted, Sheet};
use super::turn::{self, Asker};
use super::view::note;
use crate::theme;
use crate::ui::{self, Glyph, Judge, ago};

pub const GUTTER: Pixels = px(24.);
const ROWS: (usize, usize) = (1, 10);
const FACE: Pixels = px(28.);
const GAP: Pixels = px(8.);

pub struct Answer {
    pub input: Entity<TextareaState>,
    pub fresh: bool,
    top: Rc<Cell<Pixels>>,
    _typing: Subscription,
}

impl Sheet {
    pub(super) fn topic(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let topic = self.topics.get(index)?.clone();
        let newest = index == 0;
        if !newest && !self.unfolded.contains(&topic.id) {
            return Some(self.folded(&topic, cx).into_any_element());
        }
        let answer = self.answer_field(&topic, window, cx);
        let first = topic.turns[0];
        let asker = self.asker(topic.id, cx);
        let face = self.agent.face();
        let entries = topic.turns.iter().map(|index| {
            let turn = &self.session.turns()[*index];
            let body = match &self.replies[*index] {
                Some(reply) => turn::agent(&face, reply).pt_8(),
                None => turn::user(*index, &turn.text).when(*index != first, |this| this.pt_10()),
            };
            turn::menu(*index, body, &turn.text, asker.clone())
        });
        let activity = newest.then(|| self.activity(cx)).flatten();
        let id = topic.id;
        Some(
            div()
                .relative()
                .pb_12()
                .when(!newest, |this| {
                    this.pt_6().child(
                        arrow(Glyph::Down, px(30.))
                            .id(("fold", first))
                            .cursor_pointer()
                            .on_click(cx.listener(move |sheet, _, _, cx| sheet.flip(id, cx)))
                            .test_support(),
                    )
                })
                .children(entries)
                .children(activity)
                .children(self.errands_of(id, cx))
                .children(self.proposals(id, cx))
                .children(self.waiting(Some(id), cx).map(|queue| queue.pt_10()))
                .child(answer)
                .into_any_element(),
        )
    }

    fn asker(&self, topic: Uuid, cx: &mut Context<Self>) -> Option<Asker> {
        let sheet = cx.entity();
        self.branches().then(|| {
            let asker: Asker = Rc::new(move |passage, cx| {
                sheet.update(cx, |_, cx| cx.emit(Noted::Branch(topic, passage)));
            });
            asker
        })
    }

    pub fn bring(&mut self, topic: Uuid, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.topics.iter().position(|item| item.id == topic) else {
            return self.insert(text, window, cx);
        };
        if index > 0 {
            self.unfolded.insert(topic);
        }
        let input = self.editor(topic, window, cx).input.clone();
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.insert(text.to_owned(), window, cx);
        });
        self.scroll.scroll_to_reveal_item(index + NEWEST);
        cx.notify();
    }

    fn proposals(&self, topic: Uuid, cx: &mut Context<Self>) -> Vec<Div> {
        let session = self.head().id;
        let mine = self.contexts.iter().filter(|context| {
            let proposal = context.proposal.as_ref();
            proposal.is_some_and(|item| item.session == session && item.topic == topic)
        });
        mine.filter_map(|context| {
            let (sheet, id) = (cx.entity(), context.id);
            let judge: Judge = Rc::new(move |verdict, window, cx| {
                sheet.update(cx, |sheet, cx| sheet.judge(id, verdict, window, cx));
            });
            let draft = self.editing.as_ref().filter(|(editing, _)| *editing == id);
            let card = ui::proposal(context, draft.map(|(_, input)| input), &judge)?;
            Some(div().pt_6().child(card))
        })
        .collect()
    }

    fn folded(&self, topic: &Topic, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let turns = self.session.turns();
        let (first, last) = (topic.turns[0], topic.turns[topic.turns.len() - 1]);
        let text = &turns[first].text;
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let drafted = self
            .answers
            .get(&topic.id)
            .is_some_and(|answer| !blank(&answer.input, cx));
        let mut facts = Vec::new();
        if drafted {
            facts.push("rascunho".to_owned());
        }
        if topic.turns.len() > 2 {
            facts.push(format!("{} mensagens", topic.turns.len()));
        }
        facts.push(ago(turns[last].at));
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
            .child(note(facts.join(", ")).flex_none());
        let id = topic.id;
        div()
            .id(("trade", first))
            .ml(-GUTTER)
            .pl(GUTTER)
            .test_support()
            .cursor_pointer()
            .text_color(rgb(theme::GRAPHITE))
            .hover(|style| style.text_color(rgb(theme::PENCIL)))
            .on_click(cx.listener(move |sheet, _, _, cx| sheet.flip(id, cx)))
            .child(turn::menu(first, row, text, self.asker(id, cx)))
    }

    fn answer_field(
        &mut self,
        topic: &Topic,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (id, first) = (topic.id, topic.turns[0]);
        let width = self.column() - FACE - GAP;
        let label = match self.session.state() {
            State::Idle | State::Paused => "Responder",
            _ => "Responder em seguida",
        };
        let answer = self.editor(id, window, cx);
        let (input, top) = (answer.input.clone(), answer.top.clone());
        let ready = !blank(&input, cx);
        let target = input.clone();
        div()
            .id(("answer", first))
            .cursor_text()
            .on_click(move |_, window, cx| {
                target.update(cx, |input, cx| input.focus(window, cx));
            })
            .test_support()
            .pt_10()
            .flex()
            .gap(GAP)
            .on_prepaint(move |bounds, _, _| top.set(bounds.top()))
            .child(ui::face())
            .child(
                div()
                    .w(width)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        turn::written(div())
                            .w(width)
                            .text_size(px(18.))
                            .line_height(px(28.))
                            .child(Textarea::new(&input)),
                    )
                    .when(ready, |this| {
                        this.child(
                            div()
                                .flex()
                                .items_center()
                                .justify_end()
                                .gap_3()
                                .child(note("Ctrl Enter"))
                                .child(
                                    Button::new(("answer-send", first))
                                        .primary()
                                        .small()
                                        .label(label)
                                        .on_click(cx.listener(move |sheet, _, window, cx| {
                                            sheet.reply_to(id, window, cx)
                                        })),
                                ),
                        )
                    }),
            )
    }

    fn editor(&mut self, topic: Uuid, window: &mut Window, cx: &mut Context<Self>) -> &Answer {
        if !self.answers.contains_key(&topic) {
            let input = Field {
                label: "Responder no tópico",
                hint: "Responder",
                text: self.draft(Some(topic)),
                rows: ROWS,
            }
            .open(window, cx);
            let typing =
                cx.subscribe_in(
                    &input,
                    window,
                    move |sheet, _, event, window, cx| match event {
                        InputEvent::PressEnter {
                            secondary: true, ..
                        } => sheet.reply_to(topic, window, cx),
                        InputEvent::Change => {
                            if let Some(answer) = sheet.answers.get_mut(&topic) {
                                answer.fresh = true;
                            }
                            sheet.jot(cx);
                            cx.notify();
                        }
                        _ => {}
                    },
                );
            self.answers.insert(
                topic,
                Answer {
                    input,
                    fresh: false,
                    top: Rc::default(),
                    _typing: typing,
                },
            );
        }
        &self.answers[&topic]
    }

    fn reply_to(&mut self, topic: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let Some(answer) = self.answers.get_mut(&topic) else {
            return;
        };
        let (input, field) = (answer.input.clone(), answer.top.get());
        let text = input.read(cx).value();
        if text.trim().is_empty() {
            return;
        }
        answer.fresh = true;
        input.update(cx, |input, cx| input.set_value("", window, cx));
        let index = self.topics.iter().position(|item| item.id == topic);
        let start = index.and_then(|index| self.scroll.bounds_for_item(index + NEWEST));
        let ready = self.session.write(&text, Some(topic));
        self.save_draft(cx);
        if ready.is_some() {
            self.send(ready, cx);
            self.scroll.scroll_to(ListOffset {
                item_ix: NEWEST,
                offset_in_item: start
                    .map_or(px(0.), |bounds| field - bounds.top())
                    .max(px(0.)),
            });
        }
        cx.notify();
    }
}

pub fn blank(input: &Entity<TextareaState>, cx: &App) -> bool {
    input.read(cx).value().trim().is_empty()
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
