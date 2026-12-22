use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::component::menu::{ContextMenuExt as _, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Glyph, short};
use crate::theme;

pub type Detach = Rc<dyn Fn(&Path, &mut App)>;

pub fn files(paths: &[PathBuf], detach: &Detach) -> Vec<AnyElement> {
    paths
        .iter()
        .enumerate()
        .map(|(index, path)| {
            let (path, detach) = (path.clone(), detach.clone());
            file(&path)
                .id(("file", index))
                .context_menu(move |menu, _, _| {
                    let (path, detach) = (path.clone(), detach.clone());
                    menu.item(
                        PopupMenuItem::new("Desanexar").on_click(move |_, _, cx| detach(&path, cx)),
                    )
                })
                .into_any_element()
        })
        .collect()
}

pub fn file(path: &Path) -> Div {
    let glyph = if path.is_dir() {
        Glyph::Folder
    } else {
        Glyph::File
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
        .child(div().flex_1().min_w_0().truncate().child(short(path)))
}
