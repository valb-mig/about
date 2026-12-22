use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use about_core::image::drawn;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _, WindowExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glyph, short};
use crate::theme;

const TILE: Pixels = px(110.);
const GAP: Pixels = px(8.);
const LEAST: Pixels = px(40.);
const THUMB: Pixels = px(56.);
const HEAVY: u64 = 12_000_000;
const TALL: Pixels = px(200.);

pub type Detach = Rc<dyn Fn(&Path, &mut App)>;
pub type Farewell = Rc<dyn Fn(&Path) -> &'static str>;
pub type Look = Rc<dyn Fn(Vec<PathBuf>, usize, &mut Window, &mut App)>;

pub struct Files {
    scope: &'static str,
    folders: Vec<PathBuf>,
    plain: Vec<PathBuf>,
    images: Vec<PathBuf>,
    detach: Option<Detach>,
    loose: Vec<PathBuf>,
    farewell: Farewell,
    look: Look,
}

impl Files {
    pub fn new(scope: &'static str, paths: &[PathBuf], look: Look) -> Self {
        let (folders, files) = paths
            .iter()
            .cloned()
            .partition::<Vec<_>, _>(|path| path.is_dir());
        let (images, plain) = files.into_iter().partition(|path| picture(path));
        Self {
            scope,
            folders,
            plain,
            images,
            detach: None,
            loose: Vec::new(),
            farewell: Rc::new(|_| ""),
            look,
        }
    }

    pub fn detach(mut self, detach: Detach, loose: &[PathBuf], farewell: Farewell) -> Self {
        self.farewell = farewell;
        self.loose = loose.to_vec();
        self.detach = Some(detach);
        self
    }

    pub fn groups(&self, width: Pixels) -> Div {
        let count = ((width + GAP) / (TILE + GAP)).floor().max(1.);
        let tile = (width - GAP * (count - 1.)) / count;
        let mut columns = vec![Vec::new(); count as usize];
        for index in 0..self.images.len() {
            let column = index % columns.len();
            columns[column].push(index);
        }
        let grid = div()
            .image_cache(retain_all((self.scope, 1usize)))
            .flex()
            .items_start()
            .gap(GAP)
            .pt_1()
            .children(columns.into_iter().map(|column| {
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(tile)
                    .gap(GAP)
                    .children(
                        column
                            .into_iter()
                            .map(|index| self.image(index, |picture| picture.w(tile))),
                    )
            }));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .when(!self.folders.is_empty(), |this| {
                this.child(group("Pastas").children(self.rows(&self.folders)))
            })
            .when(!self.plain.is_empty() || !self.images.is_empty(), |this| {
                this.child(
                    group("Arquivos")
                        .children(self.rows(&self.plain))
                        .when(!self.images.is_empty(), |this| this.child(grid)),
                )
            })
    }

    pub fn strip(&self) -> Div {
        div()
            .w_full()
            .children(self.rows(&self.folders))
            .children(self.rows(&self.plain))
            .when(!self.images.is_empty(), |this| {
                this.child(
                    div()
                        .image_cache(retain_all((self.scope, 1usize)))
                        .flex()
                        .flex_wrap()
                        .gap(GAP)
                        .pt_1()
                        .children((0..self.images.len()).map(|index| {
                            self.image(index, |picture| {
                                picture.size(THUMB).object_fit(ObjectFit::Cover)
                            })
                        })),
                )
            })
    }

    pub fn gallery(&self) -> Div {
        div().flex().flex_wrap().gap(GAP).pt_3().children(
            (0..self.images.len())
                .map(|index| self.image(index, |picture| picture.h(TALL).max_w_full())),
        )
    }

    fn rows(&self, paths: &[PathBuf]) -> Vec<AnyElement> {
        let rows = paths.iter().map(|path| self.menu(path, file(path), false));
        rows.collect()
    }

    fn image(&self, index: usize, shape: impl Fn(Img) -> Img) -> AnyElement {
        let path = &self.images[index];
        let (images, look) = (self.images.clone(), self.look.clone());
        let picture = shape(img(path.clone())).rounded(px(6.));
        let frame = div()
            .id((self.scope, index + 2))
            .test_support()
            .cursor_pointer()
            .rounded(px(6.))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(theme::LINE))
            .min_h(LEAST)
            .min_w(LEAST)
            .bg(rgb(theme::DESK))
            .hover(|style| style.opacity(0.85))
            .on_click(move |_, window, cx| look(images.clone(), index, window, cx))
            .child(picture);
        self.menu(path, div().child(frame), true)
    }

    fn menu(&self, path: &Path, body: Div, picture: bool) -> AnyElement {
        let id = SharedString::from(format!("{}:{}", self.scope, path.display()));
        let whole = short(path);
        let body = body
            .id(ElementId::Name(id.clone()))
            .test_support()
            .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx));
        let loose = self.loose.iter().any(|item| item == path);
        let Some(detach) = self.detach.clone().filter(|_| loose) else {
            return body.into_any_element();
        };
        let farewell = (self.farewell)(path);
        let (path, again) = (path.to_owned(), detach.clone());
        let same = path.clone();
        let remove = Button::new(ElementId::Name(format!("remove-{id}").into()))
            .xsmall()
            .icon(Icon::from(Glyph::Close))
            .tooltip("Remover")
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                confirm(same.clone(), again.clone(), farewell, window, cx)
            });
        body.relative()
            .group(id.clone())
            .child(
                div()
                    .absolute()
                    .right(px(4.))
                    .top(px(4.))
                    .invisible()
                    .group_hover(id, |style| style.visible())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .rounded(px(6.))
                    .when(picture, |this| this.shadow_md())
                    .child(remove),
            )
            .context_menu(move |menu, _, _| {
                let (path, detach) = (path.clone(), detach.clone());
                menu.item(
                    PopupMenuItem::new("Remover").on_click(move |_, window, cx| {
                        confirm(path.clone(), detach.clone(), farewell, window, cx)
                    }),
                )
            })
            .into_any_element()
    }
}

fn confirm(
    path: PathBuf,
    detach: Detach,
    farewell: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let name = path.file_name().unwrap_or(path.as_os_str());
    let title = format!("Remover {}?", name.to_string_lossy());
    window.open_alert_dialog(cx, move |alert, _, _| {
        let (path, detach) = (path.clone(), detach.clone());
        alert
            .title(title.clone())
            .description(farewell)
            .show_cancel(true)
            .cancel_text("Cancelar")
            .ok_text("Remover")
            .on_ok(move |_, _, cx| {
                detach(&path, cx);
                true
            })
    });
}

pub fn picture(path: &Path) -> bool {
    let light = |facts: fs::Metadata| facts.is_file() && facts.len() < HEAVY;
    drawn(path) && fs::metadata(path).is_ok_and(light)
}

fn group(name: &'static str) -> Div {
    div().w_full().flex().flex_col().child(
        div()
            .text_size(px(13.))
            .font_medium()
            .text_color(rgb(theme::FADED))
            .child(name),
    )
}

fn file(path: &Path) -> Div {
    let (glyph, label) = match path.file_name() {
        Some(name) if !path.is_dir() => (Glyph::File, name.to_string_lossy().into_owned()),
        _ => (Glyph::Folder, short(path)),
    };
    div()
        .w_full()
        .flex()
        .items_center()
        .gap_2()
        .min_h(px(28.))
        .text_size(px(13.))
        .text_color(rgb(theme::GRAPHITE))
        .child(Icon::from(glyph).size(px(16.)).flex_none())
        .child(div().flex_1().min_w_0().truncate().child(label))
}
