use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use about_core::image::canvas;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::files::{Files, GAP, LEAST};
use super::scroller::fading;

const TILE: Pixels = px(110.);
const TALLEST: Pixels = px(230.);
const RATIO: f32 = 0.75;
const BORDER: Pixels = px(2.);

#[derive(Clone, Default)]
struct Memory {
    scroll: ScrollHandle,
    ratios: Rc<RefCell<HashMap<PathBuf, f32>>>,
}

#[derive(IntoElement)]
pub struct Shelf {
    pub files: Files,
    pub width: Pixels,
}

impl RenderOnce for Shelf {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { files, width } = self;
        let id = (files.scope, 0usize);
        let memory = window.use_keyed_state(id, cx, |_, _| Memory::default());
        let Memory { scroll, ratios } = memory.read(cx).clone();

        let count = ((width + GAP) / (TILE + GAP)).floor().max(1.);
        let tile = (width - GAP * (count - 1.)) / count;
        let mut ratios = ratios.borrow_mut();
        let heights = files.images.iter().map(|path| {
            let known = ratios.entry(path.clone());
            let tall = (tile - BORDER) * *known.or_insert_with(|| ratio(path));
            (tall + BORDER).max(LEAST)
        });
        let mut columns = vec![(px(0.), Vec::new()); count as usize];
        for (index, height) in heights.enumerate() {
            let (tall, column) = &mut columns[index % count as usize];
            column.push((index, *tall, height));
            *tall += height + GAP;
        }
        let tall = columns.iter().map(|(tall, _)| *tall - GAP);
        let tall = tall.fold(px(0.), Pixels::max);
        let room = tall.min(TALLEST);
        let most = tall - room;
        let above = (-scroll.offset().y).clamp(px(0.), most);
        let seen = |top: Pixels, height: Pixels| top < above + room && top + height > above;

        let columns = columns.into_iter().map(|(_, column)| {
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(tile)
                .gap(GAP)
                .children(column.into_iter().map(|(index, top, height)| {
                    let slot = div().flex_none().h(height).overflow_hidden();
                    slot.when(seen(top, height), |slot| {
                        slot.child(files.image(index, |picture| {
                            let picture = picture.w(tile - BORDER).h(height - BORDER);
                            picture.object_fit(ObjectFit::Cover)
                        }))
                    })
                }))
        });
        let inner = div()
            .id(id)
            .test_support()
            .h(room)
            .flex()
            .items_start()
            .gap(GAP)
            .children(columns);
        fading(&scroll, inner)
            .image_cache(retain_all((files.scope, 1usize)))
            .mt_1()
    }
}

fn ratio(path: &Path) -> f32 {
    let measured = imagesize::size(path).ok();
    let measured = measured.map(|size| (size.width as f32, size.height as f32));
    let size = measured.or_else(|| canvas(&fs::read_to_string(path).ok()?));
    let size = size.filter(|(width, height)| *width > 0. && *height > 0.);
    size.map_or(RATIO, |(width, height)| height / width)
}
