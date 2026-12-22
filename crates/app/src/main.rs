mod desk;
mod library;
mod session;
mod theme;
mod ui;

use std::env;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::{TitleBar, set_locale};
use gpui_kit::*;

use about_infra::claude::Claude;
use about_infra::disk::Disk;
use desk::Desk;
use session::Desktop;

actions!(about, [Quit]);

fn main() {
    let folder = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .and_then(|path| path.canonicalize().ok())
        .filter(|path| path.is_dir());

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            set_locale("pt-BR");
            theme::install(cx);
            desk::bind(cx);
            session::bind(cx);
            cx.bind_keys([KeyBinding::new("ctrl-q", Quit, None)]);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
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
                let desktop = Desktop {
                    agent: Rc::new(Claude),
                    store: Rc::new(Disk::user()),
                    home: env::home_dir().unwrap_or_default(),
                };
                cx.new(|cx| Desk::new(desktop, folder, window, cx))
            })
            .detach_and_log_err(cx);
        });
}
