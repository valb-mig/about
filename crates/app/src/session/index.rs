use about_core::session::State;
use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::Sheet;
use super::view::note;
use crate::theme;
use crate::ui::ago;

impl Sheet {
    pub(super) fn index_column(&self, cx: &mut Context<Self>) -> Div {
        let shown = self.shown();
        let turns = self.session.turns();
        let rows = self.index().into_iter().zip(&self.topics).enumerate();
        let rows = rows.map(|(index, ((id, name), topic))| {
            let here = shown == Some(id);
            let last = topic.turns.last().map_or(0, |turn| turns[*turn].at);
            let fact = match self.session.state() {
                State::Waiting(_) if index == 0 => "sua vez".to_owned(),
                State::Working(_) if index == 0 => "trabalhando".to_owned(),
                _ => ago(last),
            };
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
