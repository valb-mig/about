use gpui_kit::component::menu::{PopupMenu, PopupMenuItem};
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::scope::Scope;
use super::spot::Spot;

type Act = fn(&mut Desk, Spot, &mut Window, &mut Context<Desk>);

impl Desk {
    pub fn choices(
        desk: &Entity<Self>,
        spot: Spot,
        menu: PopupMenu,
        window: &mut Window,
        cx: &mut Context<PopupMenu>,
    ) -> PopupMenu {
        let item = |label: &'static str, act: Act| {
            let desk = desk.clone();
            PopupMenuItem::new(label).on_click(move |_, window, cx| {
                desk.update(cx, |desk, cx| act(desk, spot, window, cx));
            })
        };
        let owner = desk.read(cx);
        let saved = match spot {
            Spot::Thread(_) => true,
            Spot::Folder(..) => false,
            Spot::Session(thread, id) => {
                let head = owner.library.head(thread, id);
                head.is_some_and(|head| head.origin.is_none() && head.excerpt.is_some())
            }
        };
        let menu = if saved && owner.scope != Scope::of(spot) {
            menu.item(item("Abrir separado", |desk, spot, window, cx| {
                desk.part(spot, window, cx)
            }))
            .separator()
        } else {
            menu
        };
        let menu = match spot {
            Spot::Thread(_) => menu
                .item(item("Nova sessão", |desk, spot, window, cx| {
                    desk.begin(spot.thread(), None, window, cx)
                }))
                .item(item("Nova pasta", |desk, spot, window, cx| {
                    desk.begin_folder(spot.thread(), window, cx)
                }))
                .separator(),
            Spot::Folder(..) => menu
                .item(item("Nova sessão aqui", |desk, spot, window, cx| {
                    desk.begin(spot.thread(), Some(spot.id()), window, cx)
                }))
                .separator(),
            Spot::Session(..) if desk.read(cx).parent(spot).is_some() => menu,
            Spot::Session(..) => {
                let folders = Self::folders(desk, spot, cx);
                let desk = desk.clone();
                menu.submenu("Mover para", window, cx, move |menu, _, _| {
                    folders.iter().fold(menu, |menu, (name, folder)| {
                        let (desk, folder) = (desk.clone(), *folder);
                        menu.item(PopupMenuItem::new(name.clone()).on_click(move |_, _, cx| {
                            desk.update(cx, |desk, cx| desk.shift(spot, folder, cx));
                        }))
                    })
                })
                .separator()
            }
        };
        let away = match spot {
            Spot::Folder(..) => "Desfazer pasta",
            _ => "Mover para a lixeira",
        };
        menu.item(item("Renomear", |desk, spot, window, cx| {
            desk.name(spot, window, cx)
        }))
        .item(item(away, |desk, spot, window, cx| {
            desk.discard(spot, window, cx)
        }))
    }

    fn folders(desk: &Entity<Self>, spot: Spot, cx: &App) -> Vec<(SharedString, Option<Uuid>)> {
        let shelf = desk.read(cx).library.shelf(spot.thread());
        let folders = shelf.into_iter().flat_map(|shelf| &shelf.thread.folders);
        std::iter::once(("Sem pasta".into(), None))
            .chain(folders.map(|folder| (folder.name.clone().into(), Some(folder.id))))
            .collect()
    }
}
