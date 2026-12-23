use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::Sheet;
use crate::theme;

const NEAR: Pixels = px(4.);
const AWAY: Pixels = px(48.);
const TOP: Pixels = px(30.);
const CARD: Pixels = px(272.);
const TALLEST: Pixels = px(420.);

impl Sheet {
    pub(super) fn rail(&self, left: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let rail = div()
            .id("rail")
            .test_support()
            .absolute()
            .top(TOP)
            .left((left - AWAY).max(NEAR))
            .flex()
            .flex_col()
            .on_hover(cx.listener(|sheet, over: &bool, _, cx| {
                sheet.peeking = *over;
                cx.notify();
            }));
        if self.peeking {
            rail.occlude()
                .w(CARD)
                .max_h(TALLEST)
                .overflow_y_scroll()
                .p(px(6.))
                .rounded(px(10.))
                .border_1()
                .border_color(rgb(theme::palette().line))
                .bg(rgb(theme::palette().paper))
                .shadow_md()
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_between()
                        .h(theme::size(30.))
                        .pl_2()
                        .text_size(theme::size(13.))
                        .font_medium()
                        .text_color(rgb(theme::palette().faded))
                        .child("Tópicos")
                        .children(self.adder(cx)),
                )
                .children(self.names(cx))
                .into_any_element()
        } else {
            rail.px(px(6.))
                .py(px(8.))
                .overflow_hidden()
                .children(self.dashes(cx))
                .into_any_element()
        }
    }

    fn dashes(&self, cx: &App) -> Vec<Div> {
        let entries = self.entries(cx).into_iter();
        let dashes = entries.map(|entry| {
            let rest = if entry.here {
                theme::palette().ink
            } else {
                theme::palette().dim
            };
            div()
                .flex_none()
                .h(px(10.))
                .w(px(24.))
                .flex()
                .items_center()
                .child(
                    div()
                        .h(if entry.held { px(4.) } else { px(2.) })
                        .w(if entry.here { px(18.) } else { px(12.) })
                        .rounded_full()
                        .bg(rgb(entry.hue.unwrap_or(rest))),
                )
        });
        dashes.collect()
    }

    fn names(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let entries = self.entries(cx).into_iter().enumerate();
        let names = entries.map(|(index, entry)| {
            let topic = entry.topic;
            entry
                .paint(div().id(("stop", index)), theme::palette().chosen)
                .test_support()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(theme::size(30.))
                .px_2()
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme::size(14.))
                .text_color(rgb(theme::palette().graphite))
                .when(entry.here, |this| {
                    this.font_medium().text_color(rgb(theme::palette().ink))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(entry.name.clone()),
                )
                .when(topic.is_none() || entry.held, |this| {
                    this.child(entry.status().flex_none())
                })
                .children(
                    entry
                        .hue
                        .filter(|_| !entry.held)
                        .map(|color| div().flex_none().size(px(6.)).rounded_full().bg(rgb(color))),
                )
                .on_click(cx.listener(move |sheet, _, window, cx| sheet.visit(topic, window, cx)))
                .into_any_element()
        });
        names.collect()
    }
}
