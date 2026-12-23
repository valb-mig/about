use gpui_kit::component::{Root, TitleBar};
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
        window_background: WindowBackgroundAppearance::Blurred,
        window_min_size: Some(size(px(480.), px(400.))),
        ..TitleBar::window_options()
    };
    cx.open_window(options, move |window, cx| {
        let desk = cx.new(|cx| build(window, cx));
        cx.new(|cx| Root::new(desk, window, cx).bg(transparent_black()))
    })
    .detach_and_log_err(cx);
}
