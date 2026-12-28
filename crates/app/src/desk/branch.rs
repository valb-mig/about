use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::panel::{LEAST, PANEL};
use super::spot::Spot;
use crate::session::Sheet;
use crate::theme;
use crate::ui::{self, Glyph};

const HEADER: f32 = 90.;

impl Desk {
    pub fn parent(&self, spot: Spot) -> Option<Spot> {
        let Spot::Session(thread, session) = spot else {
            return None;
        };
        let origin = self.library.head(thread, session)?.origin.as_ref()?;
        self.library.head(thread, origin.session)?;
        Some(Spot::Session(thread, origin.session))
    }

    pub fn brancher(&self, cx: &mut Context<Self>) -> Option<Div> {
        let main = self.parent(self.at).unwrap_or(self.at);
        if self.page.is_some() || self.away(main.id(), cx) {
            return None;
        }
        let sheet = self.known(main.id(), cx)?;
        sheet.read(cx).branches().then(|| {
            div()
                .flex_none()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    Button::new("branch")
                        .ghost()
                        .small()
                        .icon(Icon::from(Glyph::Branch).text_color(rgb(theme::palette().faded)))
                        .tooltip("Abrir subsessão")
                        .on_click(move |_, window, cx| {
                            sheet.update(cx, |sheet, cx| sheet.branch(window, cx))
                        }),
                )
        })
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

    pub fn migrate(&mut self, full: &Entity<Sheet>, window: &mut Window, cx: &mut Context<Self>) {
        let sheet = full.read(cx);
        let (place, text) = (sheet.place(), sheet.unanswered());
        let mut head = sheet.head().next();
        head.sketch(text);
        let saved = self.library.store.save_draft(place, head.id, None, text);
        self.library.keep(saved);
        if let Some(session) = self.library.add_head(place.thread, head) {
            self.go(Spot::Session(place.thread, session), window, cx);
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
            self.root(&main, cx);
            main.update(cx, |sheet, cx| sheet.fit(size(left, room.height), cx));
        }
        let width = if split { PANEL } else { room.width };
        let height = room.height - theme::pixels(HEADER, cx);
        branch.update(cx, |sheet, cx| sheet.fit(size(width, height), cx));
        Some(
            div()
                .flex()
                .size_full()
                .when(split, |this| {
                    this.child(div().flex_none().w(left).h_full().child(main))
                })
                .child(ui::enter(
                    ElementId::Uuid(self.at.id()),
                    point(px(24.), px(0.)),
                    div()
                        .flex()
                        .flex_col()
                        .w(width)
                        .h_full()
                        .border_l_1()
                        .border_color(rgb(theme::palette().line))
                        .child(self.about_branch(parent, &branch, cx))
                        .child(div().flex_1().min_h_0().child(branch)),
                )),
        )
    }

    fn about_branch(&self, parent: Spot, branch: &Entity<Sheet>, cx: &mut Context<Self>) -> Div {
        let spot = self.at;
        let sheet = branch.read(cx);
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
                            .text_size(theme::size(17.))
                            .line_height(theme::size(24.))
                            .font_semibold()
                            .child(self.label(spot)),
                    )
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
                    .border_color(rgb(theme::palette().pencil_soft))
                    .font(theme::font(theme::AGENT, FontWeight::NORMAL))
                    .text_size(theme::size(15.))
                    .line_height(theme::size(22.))
                    .text_color(rgb(theme::palette().graphite))
                    .line_clamp(3)
                    .text_ellipsis()
                    .child(text)
            }))
    }
}
