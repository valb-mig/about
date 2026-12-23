mod desk;
mod library;
mod session;
mod shell;
mod theme;
mod ui;

use std::env;
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::async_util::unbounded;
use gpui_kit::component::set_locale;

use about_infra::claude::Claude;
use about_infra::disk::{Disk, Entry};
use desk::Desk;
use session::Desktop;

fn main() {
    let folder = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .and_then(|path| path.canonicalize().ok())
        .filter(|path| path.is_dir());

    let disk = Disk::user();
    let (sender, calls) = unbounded();
    match disk.knock(folder.as_deref()) {
        Entry::Passed => return,
        Entry::First(door) => door.answer(move |folder| {
            sender.try_send(folder).ok();
        }),
        Entry::Alone => {}
    }

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            set_locale("pt-BR");
            theme::install(cx);
            desk::bind(cx);
            session::bind(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            shell::open(cx, move |window, cx| {
                let desktop = Desktop {
                    agent: Rc::new(Claude),
                    store: Rc::new(disk),
                    home: env::home_dir().unwrap_or_default(),
                };
                let desk = Desk::new(desktop, folder, window, cx);
                desk.attend(calls, cx);
                desk
            });
        });
}
