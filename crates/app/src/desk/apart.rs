use about_core::store::Place;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Desk;
use super::fleet::{Deck, Fleet, Fresh};
use super::scope::Scope;
use super::sidebar::heading;
use super::spot::Spot;
use crate::library::Library;
use crate::shell;
use crate::theme;
use crate::ui::Glyph;

impl Desk {
    pub fn part(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let scope = Scope::of(spot);
        if let Some(deck) = self.fleet.read(cx).deck(scope) {
            return Self::send(deck, None, cx);
        }
        self.library.save_thread(spot.thread());
        let root = self.parent(self.at).unwrap_or(self.at);
        let mut first = spot;
        if scope.holds(root) {
            first = self.at;
            self.go(Spot::Thread(spot.thread()), window, cx);
        }
        if let Spot::Session(thread, session) = first
            && self.library.head(thread, session).is_none()
        {
            first = Spot::Thread(thread);
        }
        self.launch(scope, first, cx);
    }

    pub fn home(&mut self, cx: &mut Context<Self>) {
        let spot = Spot::Thread(self.at.thread());
        match self.fleet.read(cx).deck(Scope::Whole) {
            Some(deck) => Self::send(deck, Some(spot), cx),
            None => self.launch(Scope::Whole, spot, cx),
        }
    }

    pub fn launch(&self, scope: Scope, first: Spot, cx: &mut Context<Self>) {
        let (desktop, fleet) = (self.desktop.clone(), self.fleet.clone());
        let profile = self.library.profile.id;
        let main = scope == Scope::Whole;
        let kept = main.then(|| self.library.store.frame()).flatten();
        cx.defer(move |cx| {
            shell::open(kept, cx, move |window, cx| {
                let library = Library::open(desktop.store.clone(), Some(profile));
                let at = Spot::Thread(first.thread());
                let mut desk = Self::build(desktop, fleet, library, scope, at, window, cx);
                desk.go(first, window, cx);
                desk
            });
        });
    }

    pub fn send(deck: Deck, spot: Option<Spot>, cx: &mut Context<Self>) {
        cx.defer(move |cx| {
            let sent = deck.window.update(cx, |_, window, cx| {
                window.activate_window();
                let Some(spot) = spot else { return };
                deck.desk
                    .update(cx, |desk, cx| desk.reach(spot, window, cx))
                    .ok();
            });
            sent.ok();
        });
    }

    fn reach(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.shelf(spot.thread()).is_some() {
            self.go(spot, window, cx);
        }
    }

    pub fn spread(&mut self, cx: &mut Context<Self>) {
        let stale = std::mem::take(&mut self.library.stale);
        let renamed = std::mem::take(&mut self.library.renamed);
        let me = cx.entity_id();
        self.fleet.update(cx, |_, cx| {
            stale
                .into_iter()
                .for_each(|place| cx.emit(Fresh::Shelf(place, me)));
            if renamed {
                cx.emit(Fresh::Profiles(me));
            }
        });
    }

    pub fn heard(
        &mut self,
        _: &Entity<Fleet>,
        fresh: &Fresh,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match fresh {
            Fresh::Shelf(place, by) if *by != cx.entity_id() => {
                self.library.refresh(*place);
                self.steady(*place, window, cx);
            }
            Fresh::Profiles(by) if *by != cx.entity_id() => {
                if !self.library.reprofile() {
                    window.remove_window();
                }
            }
            Fresh::Asked(session) => return self.knock(*session, window, cx),
            _ => return,
        }
        cx.notify();
    }

    fn steady(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        let thread = self.at.thread();
        if place != self.library.place(thread) {
            return;
        }
        let shelf = self.library.shelf(thread).is_some();
        let here = match self.at {
            Spot::Session(thread, session) => self.library.head(thread, session).is_some(),
            _ => shelf,
        };
        if here {
            return;
        }
        let next = match shelf {
            true => Some(thread),
            false => self.library.recent(),
        };
        self.go(next.map_or(Spot::Nowhere, Spot::Thread), window, cx);
    }

    pub fn moor(&mut self, me: EntityId, cx: &mut App) {
        let (left, heir) = self.fleet.update(cx, |fleet, _| fleet.retire(me));
        for (session, sheet) in left {
            if sheet.read(cx).blank(cx) {
                let place = sheet.read(cx).place();
                self.fleet
                    .update(cx, |fleet, cx| fleet.drop_sheet(session, cx));
                self.library.store.discard_session(place, session).ok();
                continue;
            }
            let Some(heir) = heir.clone() else {
                sheet.update(cx, |sheet, cx| sheet.leave(cx));
                continue;
            };
            cx.defer(move |cx| {
                let adopted = heir.window.update(cx, |_, window, cx| {
                    let adopt = |desk: &mut Self, cx: &mut Context<Self>| {
                        desk.adopt(&sheet, window, cx);
                    };
                    heir.desk.update(cx, adopt).ok();
                });
                adopted.ok();
            });
        }
    }

    fn fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (spot, me) = (self.at, cx.entity_id());
        let root = self.parent(spot).unwrap_or(spot);
        let other = self.fleet.read(cx).showing(root.id(), me);
        self.claim(root.thread(), root.id(), window, cx);
        if let Some(deck) = other {
            self.fleet
                .update(cx, |fleet, _| fleet.show(deck.desk.entity_id(), None));
            cx.defer(move |cx| {
                let left = deck.window.update(cx, |_, window, cx| {
                    let yielded = deck.desk.update(cx, |desk, cx| desk.cede(window, cx));
                    yielded.ok();
                });
                left.ok();
            });
        }
        self.go(spot, window, cx);
    }

    fn cede(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go(Spot::Thread(self.at.thread()), window, cx);
    }

    pub fn elsewhere(&self, cx: &mut Context<Self>) -> Div {
        let spot = self.at;
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .text_color(rgb(theme::palette().faded))
            .child("Esta sessão está aberta em outra janela.")
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(Button::new("reach").label("Ir para ela").on_click(
                        cx.listener(move |desk, _, window, cx| desk.go(spot, window, cx)),
                    ))
                    .child(
                        Button::new("fetch")
                            .label("Trazer para cá")
                            .on_click(cx.listener(|desk, _, window, cx| desk.fetch(window, cx))),
                    ),
            )
    }

    pub fn homeward(&self, cx: &mut Context<Self>) -> Div {
        div().flex().p_3().child(
            Button::new("home")
                .ghost()
                .small()
                .icon(Icon::from(Glyph::Thread))
                .label("Abrir no about")
                .on_click(cx.listener(|desk, _, _, cx| desk.home(cx))),
        )
    }

    pub fn topics(&self, cx: &mut Context<Self>) -> Option<Div> {
        let root = self.parent(self.at).unwrap_or(self.at);
        let sheet = self.known(root.id(), cx);
        if sheet.as_ref().is_some_and(|sheet| sheet.read(cx).indexed()) {
            return None;
        }
        let sheet = sheet?;
        let adder = sheet.update(cx, |sheet, cx| sheet.adder(cx));
        let rows = sheet.read(cx).entries(cx).into_iter().enumerate();
        let rows = rows.map(|(index, entry)| {
            let (sheet, topic) = (sheet.clone(), entry.topic);
            entry
                .paint(div().id(("topic", index)), theme::palette().hover)
                .test_support()
                .h(theme::size(30.))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme::size(14.))
                .text_color(rgb(theme::palette().graphite))
                .when(entry.here, |this| {
                    this.font_medium().text_color(rgb(theme::palette().ink))
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(entry.name.clone()),
                )
                .when(entry.held, |this| {
                    this.child(entry.status().flex_none().pl_2())
                })
                .on_click(move |_, window, cx| {
                    sheet.update(cx, |sheet, cx| sheet.visit(topic, window, cx));
                })
        });
        Some(
            div()
                .pt_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(heading("Tópicos").px_2())
                        .children(adder),
                )
                .children(rows.collect::<Vec<_>>()),
        )
    }
}
