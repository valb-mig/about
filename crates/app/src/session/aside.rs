use about_core::session::gist;
use gpui_kit::component::Icon;
use gpui_kit::component::text::{TextView, TextViewState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::Sheet;
use crate::theme;
use crate::ui::{self, Glyph};

const SIZE: Rems = theme::size(14.5);
const SOFT: f32 = 0.65;

impl Sheet {
    pub(super) fn aside(&self, index: usize, cx: &mut Context<Self>) -> Option<Div> {
        if self.open == Some(index) {
            return None;
        }
        let asides = self.session.turns()[index].asides();
        let last = asides.last()?;
        let shown = self.asides.get(&index);
        let (glyph, title) = match shown {
            Some(_) => (Glyph::Down, "Antes da resposta".to_owned()),
            None => (Glyph::Right, gist(last)),
        };
        let count = match asides.len() {
            1 => "1 passo".to_owned(),
            count => format!("{count} passos"),
        };
        let row = div()
            .id(("aside", index))
            .test_support()
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .text_color(rgb(theme::palette().faded))
            .hover(|style| style.text_color(rgb(theme::palette().ink)))
            .on_click(cx.listener(move |sheet, _, _, cx| sheet.unfold(index, cx)))
            .child(Icon::from(glyph).size(theme::size(15.)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font(theme::font(theme::AGENT, FontWeight::NORMAL))
                    .text_size(SIZE)
                    .child(title),
            )
            .child(div().flex_none().text_size(theme::size(12.)).child(count));
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .pb_2()
                .child(row)
                .children(shown.map(|text| {
                    div()
                        .ml(px(7.))
                        .pl_4()
                        .border_l_1()
                        .border_color(rgb(theme::palette().line))
                        .child(ui::prose(TextView::new(text), SIZE).opacity(SOFT))
                })),
        )
    }

    fn unfold(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.asides.remove(&index).is_none() {
            let text = self.session.turns()[index].asides().join("\n\n");
            let text = self.dress(&text);
            let text = cx.new(|cx| TextViewState::markdown(&text, cx));
            self.asides.insert(index, text);
        }
        cx.notify();
    }

    pub(super) fn steady(&mut self, index: usize, bottom: Pixels, cx: &mut Context<Self>) {
        let reply = self.replies[index].as_ref();
        if reply.is_some_and(|reply| reply.read(cx).is_parsing()) {
            return;
        }
        let before = self.trail.fold.take_if(|(fold, _)| *fold == index);
        self.trail.tail = Some(bottom);
        if let Some((_, before)) = before
            && bottom < before
        {
            self.trail.tail = Some(before);
            self.scroll.scroll_by(bottom - before);
            cx.notify();
        }
    }
}
