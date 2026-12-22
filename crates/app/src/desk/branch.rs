use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Disableable as _, Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::panel::{LEAST, PANEL};
use super::spot::Spot;
use super::{Desk, add_topic, reveal};
use crate::session::Sheet;
use crate::theme;
use crate::ui::Glyph;

const HEADER: Pixels = px(160.);

impl Desk {
    pub fn parent(&self, spot: Spot) -> Option<Spot> {
        let Spot::Session(thread, session) = spot else {
            return None;
        };
        let origin = self.library.head(thread, session)?.origin.as_ref()?;
        self.library.head(thread, origin.session)?;
        Some(Spot::Session(thread, origin.session))
    }

    pub fn open_branch(
        &mut self,
        parent: &Entity<Sheet>,
        topic: Uuid,
        passage: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let thread = parent.read(cx).place().thread;
        let head = parent.read(cx).head().branch(topic, passage);
        if let Some(session) = head.and_then(|head| self.library.add_head(thread, head)) {
            self.go(Spot::Session(thread, session), window, cx);
        }
    }

    pub fn beside(
        &mut self,
        parent: Spot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let room = self.room;
        let main = self.sheet(parent.thread(), parent.id(), window, cx)?;
        let branch = self.sheet(self.at.thread(), self.at.id(), window, cx)?;
        let split = room.width >= PANEL + LEAST;
        let left = room.width - PANEL;
        if split {
            main.update(cx, |sheet, cx| sheet.fit(size(left, room.height), cx));
        }
        let width = if split { PANEL } else { room.width };
        let height = room.height - HEADER;
        branch.update(cx, |sheet, cx| sheet.fit(size(width, height), cx));
        Some(
            div()
                .flex()
                .size_full()
                .when(split, |this| {
                    this.child(div().flex_none().w(left).h_full().child(main))
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .w(width)
                        .h_full()
                        .border_l_1()
                        .border_color(rgb(theme::LINE))
                        .child(self.about_branch(parent, &branch, cx))
                        .child(div().flex_1().min_h_0().child(branch)),
                ),
        )
    }

    fn about_branch(&self, parent: Spot, branch: &Entity<Sheet>, cx: &mut Context<Self>) -> Div {
        let spot = self.at;
        let sheet = branch.read(cx);
        let ready = sheet.conclusion().is_some();
        let origin = sheet.head().origin.as_ref();
        let passage = origin.map(|origin| origin.passage.replace('\n', " "));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap_2()
            .px_8()
            .pt_4()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .line_clamp(2)
                            .text_size(px(17.))
                            .line_height(px(24.))
                            .font_semibold()
                            .child(self.label(spot)),
                    )
                    .children(reveal(branch, "reveal-branch", cx))
                    .children(add_topic(branch, "add-branch-topic", cx).map(|this| {
                        this.icon(Icon::from(Glyph::Plus))
                            .tooltip("Adicionar tópico")
                    }))
                    .child(
                        Button::new("close")
                            .ghost()
                            .icon(Icon::from(Glyph::Close))
                            .tooltip("Fechar")
                            .on_click(
                                cx.listener(move |desk, _, window, cx| desk.go(parent, window, cx)),
                            ),
                    ),
            )
            .children(passage.filter(|text| !text.is_empty()).map(|text| {
                div()
                    .pl_3()
                    .border_l_2()
                    .border_color(rgb(theme::PENCIL_SOFT))
                    .font(theme::font(theme::AGENT, FontWeight::NORMAL))
                    .text_size(px(15.))
                    .line_height(px(22.))
                    .text_color(rgb(theme::GRAPHITE))
                    .line_clamp(3)
                    .text_ellipsis()
                    .child(text)
            }))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(theme::FADED))
                    .child("Temporária. A sessão principal só recebe o que você trouxer."),
            )
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("bring")
                            .label("Trazer conclusão")
                            .disabled(!ready)
                            .on_click(cx.listener(move |desk, _, window, cx| {
                                desk.bring(spot, parent, window, cx)
                            })),
                    )
                    .child(
                        Button::new("discard-branch")
                            .ghost()
                            .label("Descartar")
                            .on_click(cx.listener(move |desk, _, window, cx| {
                                desk.discard(spot, window, cx)
                            })),
                    ),
            )
    }

    fn bring(&mut self, spot: Spot, parent: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let Some((branch, _)) = self.sheets.get(&spot.id()) else {
            return;
        };
        let branch = branch.read(cx);
        let (Some(text), Some(origin)) = (branch.conclusion(), &branch.head().origin) else {
            return;
        };
        let text = format!("Conclusão de \"{}\":\n\n{text}", self.label(spot));
        let topic = origin.topic;
        self.go(parent, window, cx);
        if let Some((sheet, _)) = self.sheets.get(&parent.id()) {
            sheet.update(cx, |sheet, cx| sheet.bring(topic, &text, window, cx));
        }
    }
}
