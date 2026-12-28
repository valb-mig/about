use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use about_core::image::drawn;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::folder::Folder;
use super::path::clipped;
use super::shelf::Shelf;
use super::{Glyph, confirm};
use crate::theme;

pub(super) const GAP: Pixels = px(8.);
pub(super) const LEAST: Pixels = px(40.);
const THUMB: Pixels = px(56.);
const HEAVY: u64 = 12_000_000;
const TALL: Pixels = px(200.);
const PREVIEW: Pixels = px(110.);
const TIP: Rems = theme::size(420.);

pub type Detach = Rc<dyn Fn(&Path, &mut App)>;
pub type Farewell = Rc<dyn Fn(&Path) -> &'static str>;
pub type Look = Rc<dyn Fn(Vec<PathBuf>, usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub struct Files {
    pub(super) scope: &'static str,
    folders: Vec<PathBuf>,
    plain: Vec<PathBuf>,
    pub(super) images: Vec<PathBuf>,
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
        let grid = Shelf {
            files: self.clone(),
            width,
        };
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
        self.wall(TALL).pt_3()
    }

    pub fn preview(&self) -> Div {
        self.wall(PREVIEW)
    }

    fn wall(&self, height: Pixels) -> Div {
        div().flex().flex_wrap().gap(GAP).children(
            (0..self.images.len())
                .map(|index| self.image(index, |picture| picture.h(height).max_w_full())),
        )
    }

    fn rows(&self, paths: &[PathBuf]) -> Vec<AnyElement> {
        let rows = paths.iter().map(|path| {
            let body = match path.file_name() {
                Some(name) if !path.is_dir() => {
                    row(Glyph::File, name.to_string_lossy().into_owned())
                }
                _ => div().w_full().child(Folder {
                    path: path.clone(),
                    group: self.id(path),
                    loose: self.loosens(path),
                }),
            };
            self.menu(path, body, false)
        });
        rows.collect()
    }

    fn id(&self, path: &Path) -> SharedString {
        format!("{}:{}", self.scope, path.display()).into()
    }

    fn loosens(&self, path: &Path) -> bool {
        self.detach.is_some() && self.loose.iter().any(|item| item == path)
    }

    pub(super) fn image(&self, index: usize, shape: impl Fn(Img) -> Img) -> AnyElement {
        let path = &self.images[index];
        let (images, look) = (self.images.clone(), self.look.clone());
        let picture = shape(img(path.clone())).rounded(px(6.));
        let frame = div()
            .id((self.scope, index + 2))
            .test_support()
            .cursor_pointer()
            .max_w_full()
            .rounded(px(6.))
            .overflow_hidden()
            .border_1()
            .border_color(rgb(theme::palette().line))
            .min_h(LEAST)
            .min_w(LEAST)
            .bg(rgb(theme::palette().desk))
            .hover(|style| style.opacity(0.85))
            .on_click(move |_, window, cx| look(images.clone(), index, window, cx))
            .child(picture);
        self.menu(path, div().max_w_full().child(frame), true)
    }

    fn menu(&self, path: &Path, body: Div, picture: bool) -> AnyElement {
        let id = self.id(path);
        let place = SharedString::from(clipped(path));
        let body =
            body.id(ElementId::Name(id.clone()))
                .test_support()
                .tooltip(move |window, cx| {
                    let place = place.clone();
                    Tooltip::element(move |_, _| div().max_w(TIP).truncate().child(place.clone()))
                        .build(window, cx)
                });
        let Some(detach) = self.detach.clone().filter(|_| self.loosens(path)) else {
            return body.into_any_element();
        };
        let farewell = (self.farewell)(path);
        let (path, again) = (path.to_owned(), detach.clone());
        let same = path.clone();
        let cross = Button::new(ElementId::Name(format!("remove-{id}").into()))
            .xsmall()
            .icon(Icon::from(Glyph::Close))
            .tooltip("Remover")
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                remove(same.clone(), again.clone(), farewell, window, cx)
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
                    .child(cross),
            )
            .context_menu(move |menu, _, _| {
                let (path, detach) = (path.clone(), detach.clone());
                menu.item(
                    PopupMenuItem::new("Remover").on_click(move |_, window, cx| {
                        remove(path.clone(), detach.clone(), farewell, window, cx)
                    }),
                )
            })
            .into_any_element()
    }
}

fn remove(
    path: PathBuf,
    detach: Detach,
    farewell: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let name = path.file_name().unwrap_or(path.as_os_str());
    let title = format!("Remover \"{}\"?", name.to_string_lossy());
    let act = move |_: &mut Window, cx: &mut App| detach(&path, cx);
    confirm(title, farewell, act, window, cx);
}

pub fn picture(path: &Path) -> bool {
    let light = |facts: fs::Metadata| facts.is_file() && facts.len() < HEAVY;
    drawn(path) && fs::metadata(path).is_ok_and(light)
}

fn group(name: &'static str) -> Div {
    div().w_full().flex().flex_col().child(
        div()
            .text_size(theme::size(13.))
            .font_medium()
            .text_color(rgb(theme::palette().faded))
            .child(name),
    )
}

pub(super) fn row(glyph: Glyph, label: String) -> Div {
    div()
        .w_full()
        .flex()
        .items_center()
        .gap_2()
        .min_h(theme::size(28.))
        .text_size(theme::size(13.))
        .text_color(rgb(theme::palette().graphite))
        .child(Icon::from(glyph).size(theme::size(16.)).flex_none())
        .child(div().flex_1().min_w_0().truncate().child(label))
}
