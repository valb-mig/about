use std::cell::Cell;
use std::rc::Rc;

use about_core::session::{State, Topic, Voice};
use gpui_kit::base::ElementExt as _;
use gpui_kit::base::input::Textarea;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::field::Field;
use super::sheet::{Noted, Sheet};
use super::turn::{self, Asker};
use super::view::SEND;
use crate::theme;
use crate::ui::{self, Files, Judge};

const ROWS: (usize, usize) = (1, 10);
const GAP: Pixels = px(8.);

pub struct Answer {
    pub input: Entity<TextareaState>,
    pub fresh: bool,
    top: Rc<Cell<Pixels>>,
    pub grown: Rc<Cell<bool>>,
    _typing: Subscription,
}

impl Sheet {
    pub(super) fn topic(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.shown().filter(|_| !self.composing())?;
        let Some(index) = self.topics.iter().position(|topic| topic.id == shown) else {
            let page = turn::entry(ui::user());
            let page = page.children(self.waiting(shown, Point::default(), cx));
            return Some(ui::rise(ElementId::Uuid(shown), page.pb_12()));
        };
        let (topic, newest) = (self.topics[index].clone(), index == 0);
        let foot = self.foot(&topic, window, cx);
        let first = topic.turns[0];
        let asker = self.asker(topic.id, cx);
        let look = self.looker(cx);
        let fresh = self.fresh_from;
        let latest = self.latest();
        let entries = topic.turns.iter().flat_map(|index| {
            let turn = &self.session.turns()[*index];
            let forker = self.forker(*index, cx);
            let body = match &self.replies[*index] {
                Some(reply) => {
                    let face = self.face(turn.agent.as_deref());
                    let (engine, tools) = (turn.engine.as_ref(), &turn.tools);
                    let (aside, index) = (self.aside(*index, cx), *index);
                    let sheet = cx.entity();
                    turn::agent(index, &face, engine, tools, aside, reply, forker.clone())
                        .pt_8()
                        .when(index == latest, |this| {
                            this.on_prepaint(move |bounds, _, cx| {
                                cx.defer(move |cx| {
                                    sheet.update(cx, |sheet, cx| {
                                        sheet.steady(index, bounds.bottom(), cx)
                                    });
                                });
                            })
                        })
                }
                None => turn::user(*index, &turn.text).when(*index != first, |this| this.pt_10()),
            };
            let pictures = &self.pictures[*index];
            let body = body.when(!pictures.is_empty(), |this| {
                this.child(Files::new("picture", pictures, look.clone()).gallery())
            });
            let entry = turn::menu(*index, body, &turn.text, asker.clone(), forker);
            let entry = if *index >= fresh && turn.voice == Voice::Agent {
                ui::rise(("turn-in", *index), entry)
            } else {
                entry.into_any_element()
            };
            let entry = self
                .gaze
                .light(*index, cx.entity(), entry)
                .into_any_element();
            let stem = self.stem(*index, cx).map(Div::into_any_element);
            [entry].into_iter().chain(stem)
        });
        let entries = entries.collect::<Vec<_>>();
        let activity = newest.then(|| self.activity(cx)).flatten();
        let sheet = cx.entity();
        let activity = activity.map(|activity| {
            activity.on_prepaint(move |bounds, _, cx| {
                let sheet = sheet.clone();
                cx.defer(move |cx| {
                    sheet.update(cx, |sheet, cx| sheet.chase(bounds.bottom(), cx));
                });
            })
        });
        let id = topic.id;
        let face = theme::pixels(ui::FACE, cx) + GAP;
        let queue = self.waiting(id, point(face, -face), cx);
        let author = match self.session.holding(id) {
            true => ui::sender(),
            false => ui::user(),
        };
        let (sheet, spans) = (cx.entity(), self.gaze.spans.clone());
        let page = div()
            .pb_12()
            .children(entries)
            .children(activity)
            .children(self.interrupted(id, cx))
            .children(self.errands_of(id, cx))
            .children(self.proposals(id, cx))
            .children(queue.map(|queue| turn::entry(author).pt_10().child(queue)))
            .child(foot)
            .on_prepaint(move |bounds, _, cx| {
                let spans = spans.take();
                cx.defer(move |cx| {
                    let page = bounds.top()..bounds.bottom();
                    sheet.update(cx, |sheet, cx| sheet.look(page, &spans, cx));
                });
            });
        Some(ui::rise(ElementId::Uuid(id), page))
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

    fn foot(&mut self, topic: &Topic, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let landing = std::mem::take(&mut self.landing);
        let answer = self.editor(topic.id, window, cx);
        if landing {
            answer.grown.set(true);
        }
        let (input, top) = (answer.input.clone(), answer.top.clone());
        let (grown, sheet) = (answer.grown.clone(), cx.entity());
        let notice = self.crowded(cx);
        let closed = notice.is_some() && blank(&input, cx);
        if closed && input.focus_handle(cx).is_focused(window) {
            cx.on_next_frame(window, |sheet, window, cx| sheet.settle_focus(window, cx));
        }
        let field = (!closed).then(|| self.answer_field(topic, input, cx));
        div()
            .on_prepaint(move |bounds, _, cx| {
                top.set(bounds.top());
                if grown.take() {
                    let sheet = sheet.clone();
                    cx.defer(move |cx| {
                        sheet.update(cx, |sheet, cx| {
                            sheet.follow(bounds.bottom(), cx);
                        });
                    });
                }
            })
            .children(notice.map(|notice| div().pt_8().child(notice)))
            .children(field)
    }

    fn answer_field(
        &self,
        topic: &Topic,
        input: Entity<TextareaState>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (id, first) = (topic.id, topic.turns[0]);
        let width = self.column() - theme::pixels(ui::FACE, cx) - GAP;
        let label = match self.session.state() {
            State::Idle | State::Paused => "Responder",
            _ => "Responder em seguida",
        };
        let ready = !blank(&input, cx);
        let text = input.read(cx).value();
        let preview = self.preview("answer-picture", &self.cited(&text), cx);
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
                            .text_size(theme::size(18.))
                            .line_height(theme::size(28.))
                            .child(ui::field(&input, Textarea::new(&input))),
                    )
                    .children(preview)
                    .when(ready, |this| {
                        this.child(
                            div().flex().items_center().justify_end().child(ui::keyed(
                                Button::new(("answer-send", first))
                                    .primary()
                                    .small()
                                    .label(label)
                                    .on_click(cx.listener(move |sheet, _, window, cx| {
                                        sheet.reply_to(id, window, cx)
                                    })),
                                &SEND,
                            )),
                        )
                    }),
            )
    }

    pub(super) fn editor(
        &mut self,
        topic: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> &Answer {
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
                                answer.grown.set(true);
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
                    grown: Rc::default(),
                    _typing: typing,
                },
            );
        }
        &self.answers[&topic]
    }

    fn reply_to(&mut self, topic: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let Some(answer) = self.answers.get(&topic) else {
            return;
        };
        let (input, field) = (answer.input.clone(), answer.top.get());
        let text = input.read(cx).value();
        if text.trim().is_empty() || !self.stow(&text, cx) {
            return;
        }
        if let Some(answer) = self.answers.get_mut(&topic) {
            answer.fresh = true;
        }
        input.update(cx, |input, cx| input.set_value("", window, cx));
        self.release(cx);
        self.session.hold(&text, Some(topic));
        self.save_draft(cx);
        self.hold(cx);
        if self.session.free() {
            self.trail.glide = None;
            self.trail.climb = Some(field - self.scroll.viewport_bounds().top());
        }
    }
}

pub fn blank(input: &Entity<TextareaState>, cx: &App) -> bool {
    input.read(cx).value().trim().is_empty()
}
