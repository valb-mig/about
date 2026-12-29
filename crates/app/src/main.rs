mod cli;
mod desk;
mod library;
mod session;
mod shell;
mod theme;
mod ui;

use std::env;
use std::process::ExitCode;
use std::rc::Rc;

use gpui_kit::base::async_util::unbounded;
use gpui_kit::component::set_locale;

use about_core::store::Store as _;
use about_infra::crew;
use about_infra::disk::{Disk, Entry};
use about_infra::os;
use cli::Next;
use desk::Desk;
use session::Desktop;

fn main() -> ExitCode {
    let disk = Disk::user();
    let crew = crew();
    let folder = match cli::run(&disk, &crew) {
        Next::Open(folder) => folder,
        Next::Exit(code) => return code,
    };
    if os::terminal() {
        return match os::launch(folder.as_deref()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::FAILURE,
        };
    }
    let (sender, calls) = unbounded();
    match disk.knock(folder.as_deref()) {
        Entry::Passed => return ExitCode::SUCCESS,
        Entry::First(door) => door.answer(move |visit| {
            sender.try_send(visit).ok();
        }),
        Entry::Alone => {}
    }

    crew.prepare();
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
            shell::open(disk.frame(), cx, move |window, cx| {
                let desktop = Desktop {
                    crew,
                    store: Rc::new(disk),
                    home: env::home_dir().unwrap_or_default(),
                };
                let desk = Desk::new(desktop, folder, window, cx);
                desk.attend(calls, cx);
                desk
            });
        });
    ExitCode::SUCCESS
}
