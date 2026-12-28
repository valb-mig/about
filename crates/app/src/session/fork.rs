use std::rc::Rc;

use about_core::session::Voice;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::sheet::{Noted, Sheet};
use crate::theme;
use crate::ui::Glyph;

pub const FORK: &str = "Criar branch daqui";

pub type Forker = Rc<dyn Fn(&mut App)>;

impl Sheet {
    pub(super) fn forker(&self, index: usize, cx: &mut Context<Self>) -> Option<Forker> {
        let turn = self.session.settled().get(index)?;
        if turn.voice != Voice::Agent || self.head().origin.is_some() {
            return None;
        }
        let sheet = cx.entity();
        Some(Rc::new(move |cx| {
            sheet.update(cx, |_, cx| cx.emit(Noted::Fork(index)));
        }))
    }

    pub(super) fn stem(&self, index: usize, cx: &mut Context<Self>) -> Option<Div> {
        let trunk = self.head().trunk.as_ref();
        let trunk = trunk.filter(|trunk| trunk.turns == index + 1)?;
        let name = self.trunk.as_ref().unwrap_or(&trunk.title).clone();
        let name = div().id("trunk").test_support().truncate().child(name);
        let name = match self.trunk {
            Some(_) => name
                .font_medium()
                .text_color(rgb(theme::palette().graphite))
                .cursor_pointer()
                .hover(|style| style.text_color(rgb(theme::palette().pencil)))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Noted::Trunk))),
            None => name,
        };
        Some(
            div()
                .pt_8()
                .flex()
                .items_center()
                .gap_2()
                .text_size(theme::size(13.))
                .text_color(rgb(theme::palette().faded))
                .child(Icon::from(Glyph::Fork).size(theme::size(14.)).flex_none())
                .child(div().flex_none().child("Branch de"))
                .child(name)
                .child(div().flex_1().h(px(1.)).bg(rgb(theme::palette().line))),
        )
    }
}

pub fn button(index: usize, group: SharedString, forker: Forker) -> Div {
    div()
        .flex_none()
        .invisible()
        .group_hover(group, |style| style.visible())
        .child(
            Button::new(("fork", index))
                .ghost()
                .small()
                .icon(Icon::from(Glyph::Fork).text_color(rgb(theme::palette().faded)))
                .tooltip(FORK)
                .on_click(move |_, _, cx| forker(cx)),
        )
}
