use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, WindowExt as _};
use gpui_kit::*;

use super::Glyph;
use super::picker::Picker;

const WIDTH: Pixels = px(640.);

pub type Take = Rc<dyn Fn(Vec<PathBuf>, &mut App)>;

pub fn attach(tight: bool, start: PathBuf, take: Take) -> Button {
    let button = Button::new("attach")
        .ghost()
        .icon(Icon::from(Glyph::Attach))
        .on_click(move |_, window, cx| open(start.clone(), take.clone(), window, cx));
    if tight {
        button.tooltip("Anexar")
    } else {
        button.label("Anexar")
    }
}

fn open(start: PathBuf, take: Take, window: &mut Window, cx: &mut App) {
    let picker = cx.new(|cx| Picker::new(start, take, window, cx));
    let shown = picker.clone();
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .title("Anexar")
            .w(WIDTH)
            .on_ok(|_, _, _| false)
            .child(shown.clone())
    });
    window.defer(cx, move |window, cx| {
        picker.update(cx, |picker, cx| picker.focus(window, cx));
    });
}
