use about_core::session::{Head, Turn};
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::spot::Spot;
use crate::session::Sheet;
use crate::ui::Glyph;

pub fn glyph(head: &Head) -> Glyph {
    match (&head.origin, &head.trunk) {
        (Some(_), _) => Glyph::Branch,
        (None, Some(_)) => Glyph::Fork,
        (None, None) => Glyph::Session,
    }
}

impl Desk {
    pub fn trunk(&self, spot: Spot) -> Option<Spot> {
        let Spot::Session(thread, session) = spot else {
            return None;
        };
        let trunk = self.library.head(thread, session)?.trunk.as_ref()?;
        self.library.head(thread, trunk.session)?;
        Some(Spot::Session(thread, trunk.session))
    }

    pub fn root(&self, sheet: &Entity<Sheet>, cx: &mut Context<Self>) {
        let (place, session) = (sheet.read(cx).place(), sheet.read(cx).head().id);
        let trunk = self.trunk(Spot::Session(place.thread, session));
        let name = trunk.map(|trunk| self.label(trunk));
        sheet.update(cx, |sheet, _| sheet.trunk = name);
    }

    pub fn fork(
        &mut self,
        sheet: &Entity<Sheet>,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sheet = sheet.read(cx);
        let (thread, head) = (sheet.place().thread, sheet.head().clone());
        let Some(turns) = sheet.settled().get(..=index).map(<[Turn]>::to_vec) else {
            return;
        };
        let said = turns[index].clone();
        let link = head.root().filter(|_| said.mark.is_none());
        let source = link.and_then(|link| {
            let mut archives = self.desktop.crew.archives().into_iter();
            let (_, archive) = archives.find(|(agent, _)| *agent == link.agent)?;
            Some((archive, link.id.clone()))
        });
        let Some((archive, id)) = source else {
            return self.split(thread, &head, &turns, window, cx);
        };
        let found = cx.background_spawn(async move {
            let past = archive.read(&id).ok()?;
            said.trace(&past)
        });
        cx.spawn_in(window, async move |desk, cx| {
            let (mut turns, mark) = (turns, found.await);
            turns[index].mark = mark;
            desk.update_in(cx, |desk, window, cx| {
                desk.split(thread, &head, &turns, window, cx)
            })
            .ok();
        })
        .detach();
    }

    fn split(
        &mut self,
        thread: Uuid,
        head: &Head,
        turns: &[Turn],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.library.fork(thread, head, turns) {
            self.go(Spot::Session(thread, session), window, cx);
        }
        cx.notify();
    }
}
