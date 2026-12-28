use about_core::agent::{End, Kind};
use about_core::session::Errand;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::text::TextView;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::sheet::Sheet;
use super::view::note;
use super::work;
use crate::theme;
use crate::ui::{self, Glyph};

impl Sheet {
    pub(super) fn errands_of(&self, topic: Uuid, cx: &mut Context<Self>) -> Vec<Div> {
        let errands = self.errands().iter().enumerate();
        errands
            .filter(|(_, errand)| errand.topic == topic)
            .map(|(index, errand)| self.errand(index, errand, cx))
            .collect()
    }

    fn errand(&self, index: usize, errand: &Errand, cx: &mut Context<Self>) -> Div {
        let state = match &errand.end {
            None if !errand.asks.is_empty() => note("sua vez"),
            None if errand.kind == Kind::Process => note(ui::ripple("rodando")),
            None => note(ui::ripple(work::doing(errand.step.as_ref()))),
            Some(End::Done(_)) => note("terminou"),
            Some(End::Stopped) => note("parou"),
            Some(End::Failed(_)) => note("falhou"),
        };
        let report = match &errand.end {
            Some(End::Done(text) | End::Failed(text)) if !text.is_empty() => Some(text.clone()),
            _ => None,
        };
        let open = self.reading.contains(&errand.id);
        let (id, reads) = (errand.id.clone(), report.is_some());
        let row = div()
            .id(("errand", index))
            .test_support()
            .flex()
            .items_center()
            .gap_2()
            .min_h(theme::size(28.))
            .text_size(theme::size(14.))
            .when(reads, |this| {
                this.cursor_pointer()
                    .hover(|style| style.text_color(rgb(theme::palette().pencil)))
                    .on_click(cx.listener(move |sheet, _, _, cx| {
                        if !sheet.reading.remove(&id) {
                            sheet.reading.insert(id.clone());
                        }
                        cx.notify();
                    }))
            })
            .child(
                Icon::from(match errand.kind {
                    Kind::Agent => Glyph::Branch,
                    Kind::Process => Glyph::Terminal,
                })
                .size(theme::size(15.))
                .text_color(rgb(theme::palette().faded)),
            )
            .child(div().font_medium().child(errand.title.clone()))
            .child(state.flex_1().min_w_0().truncate())
            .when(errand.running(), |this| {
                let id = errand.id.clone();
                this.child(
                    Button::new(("errand-end", index))
                        .ghost()
                        .small()
                        .icon(Icon::from(Glyph::Stop))
                        .tooltip("Parar")
                        .on_click(cx.listener(move |sheet, _, _, cx| sheet.end(&id, cx))),
                )
            });
        let asks = errand.asks.iter().map(|ask| {
            let (errand, ask) = (errand.id.clone(), ask.clone());
            let (id, sight) = (ask.id.clone(), self.sight(&ask));
            let reply = cx.listener(move |sheet: &mut Self, allow: &bool, _, cx| {
                sheet.attend(&errand, &id, *allow, cx)
            });
            work::asking(&ask, ("errand", index), sight, reply).mt_2()
        });
        div()
            .pt_4()
            .child(row)
            .children(asks.collect::<Vec<_>>())
            .children(report.filter(|_| open).map(|text| {
                let id = ElementId::NamedInteger("errand-report".into(), index as u64);
                ui::prose(TextView::markdown(id, text), theme::size(16.))
                    .ml(px(7.))
                    .pl_4()
                    .border_l_1()
                    .border_color(rgb(theme::palette().line))
            }))
    }
}
