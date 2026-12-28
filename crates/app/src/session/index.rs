use about_core::session::{Errand, State, Topic};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::Sheet;
use super::view::note;
use crate::theme;
use crate::ui::{self, Glyph, Key, ago};

const TOPIC: [Key; 3] = [Key::Ctrl, Key::Alt, Key::Letter("N")];

enum Pulse {
    Working,
    Yours,
    Held(&'static str),
}

pub struct Entry {
    pub topic: Option<Uuid>,
    pub name: String,
    pub fact: String,
    pub here: bool,
    pub hue: Option<u32>,
    pub held: bool,
}

impl Entry {
    pub fn paint<E: InteractiveElement + Styled>(&self, row: E, over: u32) -> E {
        let (base, over) = match (self.held, self.here) {
            (true, true) => (Some(theme::palette().work_firm), theme::palette().work_firm),
            (true, false) => (Some(theme::palette().work_soft), theme::palette().work_firm),
            (false, _) => (None, over),
        };
        let row = match base {
            Some(base) => row.bg(rgb(base)),
            None => row,
        };
        row.hover(|style| style.bg(rgb(over)))
    }

    pub fn status(&self) -> Div {
        let color = if self.held {
            theme::palette().work
        } else {
            theme::palette().faded
        };
        note(self.fact.clone()).text_color(rgb(color))
    }
}

impl Sheet {
    fn pulse(&self, index: usize, topic: Uuid) -> Option<Pulse> {
        let mut errands = self.errands().iter().filter(|errand| errand.topic == topic);
        match self.session.state() {
            State::Waiting(_) if index == 0 => Some(Pulse::Yours),
            _ if errands.clone().any(|errand| !errand.asks.is_empty()) => Some(Pulse::Yours),
            State::Working(_) if index == 0 => Some(Pulse::Working),
            _ if errands.any(Errand::running) => Some(Pulse::Working),
            State::Paused if index == 0 => Some(Pulse::Held("pausado")),
            _ if self.session.queued(topic) => Some(Pulse::Held(self.line(topic))),
            _ if self.session.left(topic) => Some(Pulse::Held("interrompido")),
            _ => None,
        }
    }

    fn line(&self, topic: Uuid) -> &'static str {
        if self.session.free() && self.session.holding(topic) {
            "enviando"
        } else if self.session.idle() {
            "pendente"
        } else {
            "na fila"
        }
    }

    fn fact(&self, index: usize, topic: &Topic, cx: &App) -> String {
        let last = topic.turns.last();
        let last = last.map_or(0, |turn| self.session.turns()[*turn].at);
        match self.pulse(index, topic.id) {
            Some(Pulse::Yours) => "sua vez".to_owned(),
            Some(Pulse::Working) => "trabalhando".to_owned(),
            Some(Pulse::Held(why)) => why.to_owned(),
            None if self.drafted(topic.id, cx) => "rascunho".to_owned(),
            None => ago(last),
        }
    }

    pub fn entries(&self, cx: &App) -> Vec<Entry> {
        let shown = self.shown().filter(|_| !self.composing());
        let fresh = self.sketch(cx).map(|text| Entry {
            topic: None,
            name: match text.is_empty() {
                true => "Tópico novo".to_owned(),
                false => text.clone(),
            },
            fact: if text.is_empty() { "vazio" } else { "rascunho" }.to_owned(),
            here: self.composing(),
            hue: None,
            held: false,
        });
        let queue = self.session.queue().iter().rev();
        let queue = queue.filter(|queued| !self.session.began(queued.topic));
        let queue = queue.map(|queued| Entry {
            topic: Some(queued.topic),
            name: flat(&queued.text),
            fact: self.line(queued.topic).to_owned(),
            here: shown == Some(queued.topic),
            hue: Some(theme::palette().work),
            held: true,
        });
        let topics = self.topics.iter().enumerate().map(|(index, topic)| {
            let pulse = self.pulse(index, topic.id);
            Entry {
                topic: Some(topic.id),
                name: flat(&self.session.turns()[topic.turns[0]].text),
                fact: self.fact(index, topic, cx),
                here: shown == Some(topic.id),
                held: matches!(pulse, Some(Pulse::Held(_))),
                hue: pulse.map(|pulse| match pulse {
                    Pulse::Working | Pulse::Held(_) => theme::palette().work,
                    Pulse::Yours => theme::palette().pencil,
                }),
            }
        });
        fresh.into_iter().chain(queue).chain(topics).collect()
    }

    fn sketch(&self, cx: &App) -> Option<String> {
        let text = flat(&self.compose.read(cx).value());
        (self.started() && (self.composing() || !text.is_empty())).then_some(text)
    }

    pub fn grows(&self) -> bool {
        self.started() && self.head().origin.is_none()
    }

    pub fn adder(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        self.grows().then(|| {
            let button = Button::new("add-topic")
                .ghost()
                .small()
                .icon(Icon::from(Glyph::Plus))
                .on_click(cx.listener(|sheet, _, window, cx| sheet.visit(None, window, cx)));
            ui::hinted("add-topic-hint", button, "Tópico novo", &TOPIC)
        })
    }

    pub(super) fn index_column(&self, cx: &mut Context<Self>) -> Div {
        let adder = self.adder(cx);
        let rows = self.entries(cx).into_iter().enumerate();
        let rows = rows.map(|(index, entry)| {
            let topic = entry.topic;
            let over = if entry.here {
                theme::palette().chosen
            } else {
                theme::palette().hover_soft
            };
            entry
                .paint(div().id(("index", index)), over)
                .test_support()
                .flex()
                .flex_col()
                .px_2()
                .py(px(6.))
                .mx(px(-8.))
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme::size(14.))
                .line_height(theme::size(20.))
                .text_color(rgb(theme::palette().graphite))
                .when(entry.here, |this| {
                    this.font_medium().text_color(rgb(theme::palette().ink))
                })
                .when(entry.here && !entry.held, |this| {
                    this.bg(rgb(theme::palette().chosen))
                })
                .child(
                    div()
                        .line_clamp(2)
                        .text_ellipsis()
                        .child(entry.name.clone()),
                )
                .child(entry.status())
                .on_click(cx.listener(move |sheet, _, window, cx| sheet.visit(topic, window, cx)))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .h(theme::size(28.))
                    .pb_1()
                    .text_size(theme::size(17.))
                    .font_semibold()
                    .child("Tópicos")
                    .children(adder),
            )
            .children(rows.collect::<Vec<_>>())
    }
}

fn flat(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
