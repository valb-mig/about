use std::cell::Cell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::ElementExt as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glyph, Key, hinted};
use crate::theme;

const CONTEXT: &str = "Viewer";
const LINE: Pixels = px(40.);
const SPEED: f32 = 650.;
const MOST: f32 = 12.;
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
    seen: HashSet<usize>,
    zoom: f32,
    offset: Point<Pixels>,
    grip: Option<Point<Pixels>>,
    room: Rc<Cell<Bounds<Pixels>>>,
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
        cx.on_release(|viewer, cx| {
            for index in &viewer.seen {
                let source = Resource::from(viewer.images[*index].clone());
                if let Some(Ok(image)) = cx.fetch_asset::<ImgResourceLoader>(&source) {
                    cx.drop_image(image, None);
                }
                cx.remove_asset::<ImgResourceLoader>(&source);
            }
        })
        .detach();
        Self {
            images,
            index,
            seen: HashSet::from([index]),
            zoom: 1.,
            offset: Point::default(),
            grip: None,
            room: Rc::default(),
            focus,
        }
    }

    fn step(&mut self, by: usize, cx: &mut Context<Self>) {
        self.index = (self.index + by) % self.images.len();
        self.seen.insert(self.index);
        (self.zoom, self.offset, self.grip) = (1., Point::default(), None);
        cx.notify();
    }

    fn fitted(&self, natural: Size<Pixels>) -> Size<Pixels> {
        let room = self.room.get().size;
        let fit = (room.width / natural.width).min(room.height / natural.height);
        natural.map(|side| side * fit.min(1.))
    }

    fn place(&mut self, offset: Point<Pixels>, natural: Size<Pixels>) {
        let (room, shown) = (self.room.get().size, self.fitted(natural));
        let spare = |side: Pixels, room: Pixels| ((side * self.zoom - room) / 2.).max(px(0.));
        let (x, y) = (
            spare(shown.width, room.width),
            spare(shown.height, room.height),
        );
        self.offset = point(offset.x.clamp(-x, x), offset.y.clamp(-y, y));
    }

    fn wheel(&mut self, event: &ScrollEvent, natural: Size<Pixels>, cx: &mut Context<Self>) {
        if !event.modifiers.control {
            return;
        }
        cx.stop_propagation();
        let turn = event.delta.pixel_delta(LINE).y / px(1.);
        let zoom = (self.zoom * (turn / SPEED).exp()).clamp(1., MOST);
        let cursor = event.position - self.room.get().center();
        let offset = cursor - (cursor - self.offset) * (zoom / self.zoom);
        self.zoom = zoom;
        self.place(offset, natural);
        cx.notify();
    }

    fn drag(&mut self, event: &MouseMoveEvent, natural: Size<Pixels>, cx: &mut Context<Self>) {
        let Some(grip) = self.grip else { return };
        if event.pressed_button == Some(MouseButton::Left) {
            self.place(event.position - grip, natural);
        } else {
            self.grip = None;
        }
        cx.notify();
    }

    fn picture(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let source = Resource::from(self.images[self.index].clone());
        let image = match window.use_asset::<ImgResourceLoader>(&source, cx) {
            None => return div().into_any_element(),
            Some(Err(_)) => {
                return div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child("Não deu para abrir esta imagem.")
                    .into_any_element();
            }
            Some(Ok(image)) => image,
        };
        let natural = image.size(0).map(|side| px(side.0 as f32));
        let shown = self.fitted(natural).map(|side| side * self.zoom);
        let room = self.room.get().size;
        let corner = point(
            (room.width - shown.width) / 2. + self.offset.x,
            (room.height - shown.height) / 2. + self.offset.y,
        );
        let zoomed = self.zoom > 1.;
        div()
            .id("picture")
            .test_support()
            .relative()
            .size_full()
            .overflow_hidden()
            .on_scroll(cx.listener(move |viewer, event, _, cx| viewer.wheel(event, natural, cx)))
            .when(zoomed, |this| {
                let held = self.grip.is_some();
                this.map(|this| match held {
                    true => this.cursor_grabbing(),
                    false => this.cursor_grab(),
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|viewer, event: &MouseDownEvent, _, cx| {
                        viewer.grip = Some(event.position - viewer.offset);
                        cx.notify();
                    }),
                )
                .on_mouse_move(
                    cx.listener(move |viewer, event, _, cx| viewer.drag(event, natural, cx)),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|viewer, _, _, cx| {
                        viewer.grip = None;
                        cx.notify();
                    }),
                )
            })
            .child(
                img(image)
                    .absolute()
                    .left(corner.x)
                    .top(corner.y)
                    .w(shown.width)
                    .h(shown.height),
            )
            .into_any_element()
    }
}

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self.images[self.index].file_name();
        let name = name.unwrap_or_default().to_string_lossy().into_owned();
        let room = self.room.clone();
        let (count, many) = (self.images.len(), self.images.len() > 1);
        let act = |id: &'static str, glyph: Glyph| {
            Button::new(id)
                .ghost()
                .icon(Icon::from(glyph).text_color(rgb(theme::LIGHT.paper)))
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
            .flex()
            .flex_col()
            .size_full()
            .p_4()
            .gap_4()
            .text_color(rgb(theme::LIGHT.paper))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .text_size(theme::size(14.))
                    .child(div().min_w_0().truncate().font_medium().child(name))
                    .when(many, |this| {
                        this.child(
                            div()
                                .flex_none()
                                .text_color(rgb(theme::LIGHT.line))
                                .child(format!("{} de {count}", self.index + 1)),
                        )
                    })
                    .child(div().flex_1())
                    .child(hinted(
                        "close-hint",
                        act("viewer-close", Glyph::Close)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(DismissEvent))),
                        "Fechar",
                        &[Key::Esc],
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(side().when(many, |this| {
                        this.child(hinted(
                            "previous-hint",
                            act("viewer-previous", Glyph::Left).on_click(cx.listener(
                                |viewer, _, _, cx| viewer.step(viewer.images.len() - 1, cx),
                            )),
                            "Anterior",
                            &[Key::Left],
                        ))
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .on_prepaint(move |bounds, window, _| {
                                if room.replace(bounds) != bounds {
                                    window.refresh();
                                }
                            })
                            .child(self.picture(window, cx)),
                    )
                    .child(side().justify_end().when(many, |this| {
                        this.child(hinted(
                            "next-hint",
                            act("viewer-next", Glyph::Right)
                                .on_click(cx.listener(|viewer, _, _, cx| viewer.step(1, cx))),
                            "Próxima",
                            &[Key::Right],
                        ))
                    })),
            )
            .bg(rgba(VEIL))
    }
}

#[cfg(test)]
impl Viewer {
    pub fn view(&self) -> (f32, Point<Pixels>) {
        (self.zoom, self.offset)
    }
}
