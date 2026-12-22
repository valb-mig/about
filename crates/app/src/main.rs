mod desk;
mod library;
mod session;
mod shell;
mod theme;
mod ui;

use std::env;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::set_locale;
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
            shell::open(cx, move |window, cx| {
                let desktop = Desktop {
                    agent: Rc::new(Claude),
                    store: Rc::new(Disk::user()),
                    home: env::home_dir().unwrap_or_default(),
                };
                Desk::new(desktop, folder, window, cx)
            });
        });
}
