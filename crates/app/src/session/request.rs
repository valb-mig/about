use about_core::agent::Ask;
use about_core::session::State;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::Sheet;
use super::view::note;
use super::work;
use crate::theme;
use crate::ui::Glyph;

const WIDTH: Pixels = px(440.);
const TALLEST: Pixels = px(480.);

struct Request {
    ask: Ask,
    errand: Option<(String, String)>,
}

impl Sheet {
    pub(super) fn requests(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if self.pending().is_empty() {
            return None;
        }
        let sheet = cx.entity();
        let icon = Icon::from(Glyph::Request).text_color(rgb(theme::PENCIL));
        Some(
            Popover::new("requests")
                .anchor(Anchor::BottomRight)
                .trigger(
                    Button::new("requests-button")
                        .ghost()
                        .small()
                        .icon(icon)
                        .tooltip("Pedido de permissão"),
                )
                .content(move |_, _, cx| sheet.update(cx, |sheet, cx| sheet.cards(cx))),
        )
    }

    fn pending(&self) -> Vec<Request> {
        let main = match self.session.state() {
            State::Waiting(ask) => Some(Request {
                ask: ask.clone(),
                errand: None,
            }),
            _ => None,
        };
        let errands = self.errands().iter().flat_map(|errand| {
            errand.asks.iter().map(|ask| Request {
                ask: ask.clone(),
                errand: Some((errand.id.clone(), errand.title.clone())),
            })
        });
        main.into_iter().chain(errands).collect()
    }

    fn cards(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let requests = self.pending().into_iter().enumerate();
        let cards = requests.map(|(index, Request { ask, errand })| {
            let id = ask.id.clone();
            let title = errand.as_ref().map(|(_, title)| title.clone());
            let reply = cx.listener(move |sheet: &mut Self, allow: &bool, _, cx| match &errand {
                Some((errand, _)) => sheet.attend(errand, &id, *allow, cx),
                None => sheet.answer(&id, *allow, cx),
            });
            let card = work::asking(&ask, ("request", index), reply, cx);
            div()
                .flex()
                .flex_col()
                .gap_1()
                .children(title.map(note))
                .child(card.border_0().p_0())
        });
        div()
            .id("cards")
            .flex()
            .flex_col()
            .gap_6()
            .w(WIDTH)
            .max_h(TALLEST)
            .overflow_y_scroll()
            .children(cards.collect::<Vec<_>>())
    }
}
