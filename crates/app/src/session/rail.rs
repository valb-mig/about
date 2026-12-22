use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::index::Pulse;
use super::sheet::Sheet;
use crate::theme;

const STEP: Pixels = px(28.);
const WIDTH: Pixels = px(20.);
const NEAR: Pixels = px(4.);
const AWAY: Pixels = px(44.);
const TOP: Pixels = px(32.);

impl Sheet {
    pub(super) fn rail(&self, left: Pixels, cx: &mut Context<Self>) -> Stateful<Div> {
        let shown = self.shown();
        let count = self.topics.len();
        let stops = self.index().into_iter().zip(&self.topics).enumerate();
        let stops = stops.map(|(index, ((id, name), topic))| {
            let here = shown == Some(id);
            let color = match self.pulse(index, id) {
                Some(Pulse::Working) => theme::WORK,
                Some(Pulse::Yours) => theme::PENCIL,
                None if here => theme::PENCIL,
                None => theme::DIM,
            };
            let tip = format!("{name} ({})", self.fact(index, topic, cx));
            let half = STEP / 2.;
            let line = div()
                .absolute()
                .left(WIDTH / 2. - px(1.))
                .w(px(2.))
                .top(if index == 0 { half } else { px(0.) })
                .bottom(if index + 1 == count { half } else { px(0.) })
                .bg(rgb(theme::LINE));
            let side = if here { px(16.) } else { px(12.) };
            div()
                .id(("stop", index))
                .test_support()
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(WIDTH)
                .h(STEP)
                .cursor_pointer()
                .child(line)
                .child(
                    div()
                        .relative()
                        .size(side)
                        .rounded_full()
                        .border_2()
                        .border_color(rgb(theme::PAPER))
                        .bg(rgb(color)),
                )
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                .on_click(cx.listener(move |sheet, _, _, cx| sheet.visit(id, cx)))
        });
        div()
            .id("rail")
            .absolute()
            .top(TOP)
            .bottom_0()
            .left((left - AWAY).max(NEAR))
            .w(WIDTH)
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .children(stops.collect::<Vec<_>>())
    }
}
