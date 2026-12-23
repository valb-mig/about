use about_core::session::{Errand, State, Topic};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::Sheet;
use super::view::note;
use crate::theme;
use crate::ui::{Glyph, ago};

enum Pulse {
    Working,
    Yours,
}

pub struct Entry {
    pub topic: Option<Uuid>,
    pub name: String,
    pub fact: String,
    pub here: bool,
    pub hue: Option<u32>,
}

impl Sheet {
    fn pulse(&self, index: usize, topic: Uuid) -> Option<Pulse> {
        let mut errands = self.errands().iter().filter(|errand| errand.topic == topic);
        match self.session.state() {
            State::Waiting(_) if index == 0 => Some(Pulse::Yours),
            _ if errands.clone().any(|errand| !errand.asks.is_empty()) => Some(Pulse::Yours),
            State::Working(_) if index == 0 => Some(Pulse::Working),
            _ if errands.any(Errand::running) => Some(Pulse::Working),
            _ => None,
        }
    }

    fn fact(&self, index: usize, topic: &Topic, cx: &App) -> String {
        let last = topic.turns.last();
        let last = last.map_or(0, |turn| self.session.turns()[*turn].at);
        match self.pulse(index, topic.id) {
            Some(Pulse::Yours) => "sua vez".to_owned(),
            Some(Pulse::Working) => "trabalhando".to_owned(),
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
        });
        let topics = self.topics.iter().enumerate().map(|(index, topic)| {
            let text = &self.session.turns()[topic.turns[0]].text;
            Entry {
                topic: Some(topic.id),
                name: text.split_whitespace().collect::<Vec<_>>().join(" "),
                fact: self.fact(index, topic, cx),
                here: shown == Some(topic.id),
                hue: self.pulse(index, topic.id).map(|pulse| match pulse {
                    Pulse::Working => theme::WORK,
                    Pulse::Yours => theme::PENCIL,
                }),
            }
        });
        fresh.into_iter().chain(topics).collect()
    }

    fn sketch(&self, cx: &App) -> Option<String> {
        let text = self.compose.read(cx).value();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        (self.started() && (self.composing() || !text.is_empty())).then_some(text)
    }

    pub fn adder(&self, cx: &mut Context<Self>) -> Option<Button> {
        let offered = self.started() && self.head().origin.is_none();
        offered.then(|| {
            Button::new("add-topic")
                .ghost()
                .small()
                .icon(Icon::from(Glyph::Plus))
                .tooltip("Tópico novo")
                .on_click(cx.listener(|sheet, _, window, cx| sheet.visit(None, window, cx)))
        })
    }

    pub(super) fn index_column(&self, cx: &mut Context<Self>) -> Div {
        let adder = self.adder(cx);
        let rows = self.entries(cx).into_iter().enumerate();
        let rows = rows.map(|(index, entry)| {
            let topic = entry.topic;
            div()
                .id(("index", index))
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
                .text_color(rgb(theme::GRAPHITE))
                .when(entry.here, |this| {
                    this.bg(rgb(theme::DESK))
                        .font_medium()
                        .text_color(rgb(theme::INK))
                })
                .when(!entry.here, |this| {
                    this.hover(|style| style.bg(rgb(theme::HOVER_SOFT)))
                })
                .child(div().line_clamp(2).text_ellipsis().child(entry.name))
                .child(note(entry.fact))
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
