use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

pub fn confirm(
    title: String,
    text: impl Into<SharedString>,
    act: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (text, act) = (text.into(), Rc::new(act));
    window.open_alert_dialog(cx, move |alert, _, _| {
        let act = act.clone();
        alert
            .title(title.clone())
            .description(text.clone())
            .show_cancel(true)
            .cancel_text("Cancelar")
            .ok_text("Remover")
            .on_ok(move |_, window, cx| {
                let act = act.clone();
                window.defer(cx, move |window, cx| act(window, cx));
                true
            })
    });
}
