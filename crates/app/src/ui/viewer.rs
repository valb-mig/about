use std::path::PathBuf;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Glyph;
use crate::theme;

const CONTEXT: &str = "Viewer";
const VEIL: u32 = 0x0B1118EE;

actions!(viewer, [Close, Next, Previous]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Close, Some(CONTEXT)),
        KeyBinding::new("right", Next, Some(CONTEXT)),
        KeyBinding::new("left", Previous, Some(CONTEXT)),
    ]);
}

pub struct Viewer {
    images: Vec<PathBuf>,
    index: usize,
    whole: bool,
    focus: FocusHandle,
}

impl EventEmitter<DismissEvent> for Viewer {}

impl Viewer {
    pub fn new(
        images: Vec<PathBuf>,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            images,
            index,
            whole: false,
            focus,
        }
    }

    fn step(&mut self, by: usize, cx: &mut Context<Self>) {
        self.index = (self.index + by) % self.images.len();
        self.whole = false;
        cx.notify();
    }

    fn picture(&self, cx: &mut Context<Self>) -> AnyElement {
        let path = self.images[self.index].clone();
        let toggle = cx.listener(|viewer, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            viewer.whole = !viewer.whole;
            cx.notify();
        });
        if self.whole {
            return div()
                .id(("whole", self.index))
                .size_full()
                .overflow_scrollbar()
                .child(
                    div()
                        .id("picture")
                        .test_support()
                        .cursor_pointer()
                        .on_click(toggle)
                        .child(img(path).flex_none()),
                )
                .into_any_element();
        }
        div()
            .id("picture")
            .test_support()
            .relative()
            .size_full()
            .cursor_pointer()
            .on_click(toggle)
            .child(
                img(path)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::ScaleDown),
            )
            .into_any_element()
    }
}

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.images[self.index].file_name();
        let name = name.unwrap_or_default().to_string_lossy().into_owned();
        let (count, many) = (self.images.len(), self.images.len() > 1);
        let act = |id: &'static str, glyph: Glyph, tip: &'static str| {
            Button::new(id)
                .ghost()
                .icon(Icon::from(glyph).text_color(rgb(theme::PAPER)))
                .tooltip(tip)
        };
        let side = || div().flex().flex_none().items_center().w(px(48.));
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|_, _: &Close, _, cx| cx.emit(DismissEvent)))
            .on_action(cx.listener(|viewer, _: &Next, _, cx| viewer.step(1, cx)))
            .on_action(
                cx.listener(|viewer, _: &Previous, _, cx| viewer.step(viewer.images.len() - 1, cx)),
            )
            .occlude()
            .image_cache(retain_all("viewer"))
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_4()
            .text_color(rgb(theme::PAPER))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_size(px(14.))
                    .child(div().min_w_0().truncate().font_medium().child(name))
                    .when(many, |this| {
                        this.child(
                            div()
                                .flex_none()
                                .text_color(rgb(theme::LINE))
                                .child(format!("{} de {count}", self.index + 1)),
                        )
                    })
                    .child(div().flex_1())
                    .child(
                        act("viewer-close", Glyph::Close, "Fechar")
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(DismissEvent))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(side().when(many, |this| {
                        this.child(act("viewer-previous", Glyph::Left, "Anterior").on_click(
                            cx.listener(|viewer, _, _, cx| {
                                viewer.step(viewer.images.len() - 1, cx)
                            }),
                        ))
                    }))
                    .child(div().flex_1().min_w_0().h_full().child(self.picture(cx)))
                    .child(side().justify_end().when(many, |this| {
                        this.child(
                            act("viewer-next", Glyph::Right, "Próxima")
                                .on_click(cx.listener(|viewer, _, _, cx| viewer.step(1, cx))),
                        )
                    })),
            )
            .bg(rgba(VEIL))
    }
}
