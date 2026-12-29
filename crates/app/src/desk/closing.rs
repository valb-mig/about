use about_core::post::{Echo, Reply};
use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

use super::fleet::Fleet;
use super::{Desk, NEW, Quit};
use crate::ui;

const NAMED: usize = 3;

impl Desk {
    pub fn guard(fleet: &Entity<Fleet>, window: &Window, cx: &App) {
        let fleet = fleet.downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            fleet
                .upgrade()
                .is_none_or(|fleet| Self::closes(&fleet, window, cx))
        });
    }

    pub fn closes(fleet: &Entity<Fleet>, window: &mut Window, cx: &mut App) -> bool {
        let last = fleet.read(cx).decks().len() < 2;
        !last || !warn(fleet, |window, _| window.remove_window(), window, cx)
    }

    pub fn retire(fleet: &Entity<Fleet>, force: bool, reply: &Reply, cx: &mut App) {
        let names = busy(fleet, cx);
        if names.is_empty() || force {
            cx.quit();
        } else {
            reply(Echo::Lost(words(&names).1));
        }
    }

    pub fn quits(fleet: &Entity<Fleet>, cx: &mut App) {
        let fleet = fleet.downgrade();
        cx.on_action(move |_: &Quit, cx| {
            let fleet = fleet.clone();
            cx.defer(move |cx| {
                let warned = fleet.upgrade().is_some_and(|fleet| {
                    let decks = fleet.read(cx).decks();
                    let active = cx.active_window();
                    let here = decks.iter().find(|deck| Some(deck.window) == active);
                    let window = here.or(decks.first()).map(|deck| deck.window);
                    window.is_some_and(|handle| {
                        let warned = handle.update(cx, |_, window, cx| {
                            let warned = warn(&fleet, |_, cx| cx.quit(), window, cx);
                            if warned {
                                window.activate_window();
                            }
                            warned
                        });
                        warned.unwrap_or(false)
                    })
                });
                if !warned {
                    cx.quit();
                }
            });
        });
    }
}

pub fn warn(
    fleet: &Entity<Fleet>,
    leave: fn(&mut Window, &mut App),
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let names = busy(fleet, cx);
    if names.is_empty() {
        return false;
    }
    let (title, text) = words(&names);
    window.close_all_dialogs(cx);
    ui::ask(title, text, "Fechar mesmo assim", leave, window, cx);
    true
}

pub fn busy(fleet: &Entity<Fleet>, cx: &App) -> Vec<String> {
    let sheets = fleet.read(cx).sheets().into_iter();
    let busy = sheets.filter(|sheet| sheet.read(cx).busy());
    let names = busy.map(|sheet| match sheet.read(cx).head().title.as_str() {
        "" => format!("\"{NEW}\""),
        title => format!("\"{title}\""),
    });
    let mut names = names.collect::<Vec<_>>();
    names.sort();
    names
}

fn words(names: &[String]) -> (String, String) {
    let (title, verb) = match names.len() {
        1 => (
            "Fechar com uma sessão rolando?".to_owned(),
            "ainda não terminou",
        ),
        count => (
            format!("Fechar com {count} sessões rolando?"),
            "ainda não terminaram",
        ),
    };
    let shown = names.iter().take(NAMED).cloned().collect::<Vec<_>>();
    let mut list = shown.join(", ");
    if names.len() > NAMED {
        list = format!("{list} e mais {}", names.len() - NAMED);
    }
    let text = format!(
        "{list} {verb}. Se fechar agora, o agente para no meio. A conversa fica guardada para você retomar depois."
    );
    (title, text)
}
