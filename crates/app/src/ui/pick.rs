use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::*;

use super::Glyph;

pub type Take = Rc<dyn Fn(Vec<PathBuf>, &mut App)>;

pub fn attach(tight: bool, take: Take) -> impl IntoElement {
    let button = Button::new("attach")
        .ghost()
        .icon(Icon::from(Glyph::Attach));
    let button = if tight {
        button.tooltip("Anexar")
    } else {
        button.label("Anexar")
    };
    button.dropdown_menu(move |menu, _, _| {
        let item = |label: &'static str, folders: bool| {
            let take = take.clone();
            PopupMenuItem::new(label).on_click(move |_, _, cx| pick(folders, take.clone(), cx))
        };
        menu.item(item("Arquivos ou imagens", false))
            .item(item("Pastas", true))
    })
}

fn pick(folders: bool, take: Take, cx: &mut App) {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: !folders,
        directories: folders,
        multiple: true,
        prompt: Some("Anexar".into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = paths.await {
            cx.update(|cx| take(paths, cx));
        }
    })
    .detach();
}
