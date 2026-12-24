use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::page::Page;
use super::picker::{Choice, Picker};
use super::spot::Spot;

impl Desk {
    pub fn imports(&self) -> bool {
        !self.desktop.crew.archives().is_empty()
    }

    pub fn begin_import(&mut self, thread: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let near = self.library.shelf(thread);
        let near = near.map_or_else(Vec::new, |shelf| shelf.thread.attached.clone());
        let (archives, known) = (self.desktop.crew.archives(), self.library.links());
        let picker = cx.new(|cx| Picker::new(archives, known, near, window, cx));
        let heard = cx.subscribe_in(&picker, window, move |desk, _, choice, window, cx| {
            match choice {
                Choice::Cancel => {
                    desk.page = None;
                    desk.return_focus(window, cx);
                }
                Choice::Take(taken, loss) => {
                    let mut loss = loss.clone();
                    let mut sessions = Vec::new();
                    for (past, turns) in taken {
                        sessions.extend(desk.library.import(thread, past, turns));
                        loss = loss.or(desk.library.loss.take());
                    }
                    desk.library.loss = loss;
                    let spot = match sessions[..] {
                        [session] => Spot::Session(thread, session),
                        _ => Spot::Thread(thread),
                    };
                    desk.go(spot, window, cx);
                }
            }
            cx.notify();
        });
        self.page = Some((Page::Picker(picker), heard));
        cx.notify();
    }
}
