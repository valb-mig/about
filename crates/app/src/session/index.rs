use about_core::session::{Errand, State, Topic};
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::Sheet;
use super::view::note;
use crate::theme;
use crate::ui::ago;

pub(super) enum Pulse {
    Working,
    Yours,
}

impl Sheet {
    pub(super) fn pulse(&self, index: usize, topic: Uuid) -> Option<Pulse> {
        let mut errands = self.errands().iter().filter(|errand| errand.topic == topic);
        match self.session.state() {
            State::Waiting(_) if index == 0 => Some(Pulse::Yours),
            _ if errands.clone().any(|errand| !errand.asks.is_empty()) => Some(Pulse::Yours),
            State::Working(_) if index == 0 => Some(Pulse::Working),
            _ if errands.any(Errand::running) => Some(Pulse::Working),
            _ => None,
        }
    }

    pub(super) fn fact(&self, index: usize, topic: &Topic, cx: &App) -> String {
        let last = topic.turns.last();
        let last = last.map_or(0, |turn| self.session.turns()[*turn].at);
        match self.pulse(index, topic.id) {
            Some(Pulse::Yours) => "sua vez".to_owned(),
            Some(Pulse::Working) => "trabalhando".to_owned(),
            None if self.drafted(topic.id, cx) => "rascunho".to_owned(),
            None => ago(last),
        }
    }

    pub(super) fn index_column(&self, cx: &mut Context<Self>) -> Div {
        let shown = self.shown();
        let rows = self.index().into_iter().zip(&self.topics).enumerate();
        let rows = rows.map(|(index, ((id, name), topic))| {
            let here = shown == Some(id);
            let fact = self.fact(index, topic, cx);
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
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(rgb(theme::GRAPHITE))
                .when(here, |this| {
                    this.bg(rgb(theme::DESK))
                        .font_medium()
                        .text_color(rgb(theme::INK))
                })
                .when(!here, |this| {
                    this.hover(|style| style.bg(rgb(theme::HOVER_SOFT)))
                })
                .child(div().line_clamp(2).text_ellipsis().child(name))
                .child(note(fact))
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.visit(id, cx)))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .pb_1()
                    .text_size(px(17.))
                    .font_semibold()
                    .child("Tópicos"),
            )
            .children(rows.collect::<Vec<_>>())
    }
}
