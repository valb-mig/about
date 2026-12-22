use gpui_kit::component::TitleBar;
use gpui_kit::*;

use crate::desk::Desk;

pub fn open(cx: &mut App, build: impl FnOnce(&mut Window, &mut Context<Desk>) -> Desk + 'static) {
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("about".into()),
            ..TitleBar::title_bar_options()
        }),
        window_decorations: Some(WindowDecorations::Client),
        app_id: Some("about".into()),
        window_min_size: Some(size(px(480.), px(400.))),
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| build(window, cx))
    })
    .detach_and_log_err(cx);
}
