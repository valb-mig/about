use std::path::PathBuf;

use gpui_kit::base::async_util::Receiver;
use gpui_kit::*;

use super::Desk;
use super::fleet::Fleet;
use super::scope::Scope;
use super::spot::Spot;

impl Desk {
    pub fn attend(&self, calls: Receiver<Option<PathBuf>>, cx: &mut App) {
        let fleet = self.fleet.downgrade();
        cx.spawn(async move |cx| {
            while let Ok(folder) = calls.recv().await {
                let Some(fleet) = fleet.upgrade() else { break };
                cx.update(|cx| Self::receive(&fleet, folder, cx));
            }
        })
        .detach();
    }

    pub fn receive(fleet: &Entity<Fleet>, folder: Option<PathBuf>, cx: &mut App) {
        let fleet = fleet.read(cx);
        let whole = fleet.deck(Scope::Whole);
        let Some(deck) = whole.clone().or(fleet.decks().pop()) else {
            return;
        };
        let received = deck.window.update(cx, |_, window, cx| {
            deck.desk.update(cx, |desk, cx| match (whole, folder) {
                (Some(_), folder) => {
                    window.activate_window();
                    if let Some(folder) = folder {
                        desk.enter(folder, window, cx);
                    }
                }
                (None, Some(folder)) => {
                    let thread = desk.library.thread_at(folder);
                    desk.launch(Scope::Whole, Spot::Thread(thread), cx);
                    cx.notify();
                }
                (None, None) => desk.home(cx),
            })
        });
        received.ok();
    }

    fn enter(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let thread = self.library.thread_at(folder);
        if self.bare(thread) {
            self.begin(thread, None, window, cx);
        } else {
            self.go(Spot::Thread(thread), window, cx);
        }
    }
}
