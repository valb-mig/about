use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::index::Pulse;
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
                .border_color(rgb(theme::LINE))
                .bg(rgb(theme::PAPER))
                .shadow_md()
                .children(self.names(cx))
                .into_any_element()
        } else {
            rail.px(px(6.))
                .py(px(8.))
                .overflow_hidden()
                .children(self.dashes())
                .into_any_element()
        }
    }

    fn dashes(&self) -> Vec<Div> {
        let shown = self.shown();
        let topics = self.topics.iter().enumerate();
        let dashes = topics.map(|(index, topic)| {
            let here = shown == Some(topic.id);
            let color = self.hue(index, topic.id);
            let color = color.unwrap_or(if here { theme::INK } else { theme::DIM });
            div()
                .flex_none()
                .h(px(10.))
                .w(px(24.))
                .flex()
                .items_center()
                .child(
                    div()
                        .h(px(2.))
                        .w(if here { px(18.) } else { px(12.) })
                        .rounded_full()
                        .bg(rgb(color)),
                )
        });
        dashes.collect()
    }

    fn names(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let shown = self.shown();
        let topics = self.index().into_iter().enumerate();
        let names = topics.map(|(index, (id, name))| {
            let here = shown == Some(id);
            div()
                .id(("stop", index))
                .test_support()
                .flex()
                .flex_none()
                .items_center()
                .gap_2()
                .h(px(30.))
                .px_2()
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(px(14.))
                .text_color(rgb(theme::GRAPHITE))
                .hover(|style| style.bg(rgb(theme::DESK)))
                .when(here, |this| this.font_medium().text_color(rgb(theme::INK)))
                .child(div().flex_1().min_w_0().truncate().child(name))
                .children(
                    self.hue(index, id)
                        .map(|color| div().flex_none().size(px(6.)).rounded_full().bg(rgb(color))),
                )
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.visit(id, cx)))
                .into_any_element()
        });
        names.collect()
    }

    fn hue(&self, index: usize, topic: Uuid) -> Option<u32> {
        self.pulse(index, topic).map(|pulse| match pulse {
            Pulse::Working => theme::WORK,
            Pulse::Yours => theme::PENCIL,
        })
    }
}
