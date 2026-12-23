use about_core::agent::Tuning;
use about_core::post::{Echo, Post, Reply, Target};
use about_core::session::Head;
use about_core::store::Place;
use about_infra::disk::Visit;
use gpui_kit::*;
use uuid::Uuid;

use super::Desk;
use super::fleet::Fleet;
use super::scope::Scope;
use super::spot::Spot;
use crate::session::Sheet;

const GONE: &str = "essa conversa não existe mais";

impl Desk {
    pub fn accept(fleet: &Entity<Fleet>, visit: Visit, cx: &mut App) {
        let (post, reply) = match visit {
            Visit::Open(folder) => return Self::receive(fleet, folder, cx),
            Visit::Quit(force, reply) => return Self::retire(fleet, force, &reply, cx),
            Visit::Post(post, reply) => (post, reply),
        };
        let Some(deck) = fleet.read(cx).host() else {
            return;
        };
        let accepted = deck.window.update(cx, |_, window, cx| {
            deck.desk
                .update(cx, |desk, cx| desk.hand(post, reply, window, cx))
        });
        accepted.ok();
    }

    fn hand(&mut self, post: Post, reply: Reply, window: &mut Window, cx: &mut Context<Self>) {
        let known = match post.to {
            Target::Session(..) => self.addressed(&post.to, window, cx),
            _ => None,
        };
        let before = match &known {
            Some(sheet) => sheet.read(cx).tuning().clone(),
            None => self.standard(&post.to),
        };
        let (agent, model) = (post.agent.as_deref(), post.model.as_deref());
        let tuning = match self.desktop.crew.adjust(&before, agent, model) {
            Ok(tuning) => tuning,
            Err(unknown) => return reply(Echo::Lost(unknown.to_string())),
        };
        let Some(sheet) = known.or_else(|| self.addressed(&post.to, window, cx)) else {
            return reply(Echo::Lost(GONE.to_owned()));
        };
        if tuning != before {
            sheet.update(cx, |sheet, cx| sheet.tune(tuning, cx));
        }
        let called = matches!(post.to, Target::Caller(_));
        sheet.update(cx, |sheet, cx| sheet.post(post, reply, cx));
        if called {
            let sheet = sheet.read(cx);
            let spot = Spot::Session(sheet.place().thread, sheet.head().id);
            self.present(spot, window, cx);
        }
        cx.notify();
    }

    fn standard(&self, to: &Target) -> Tuning {
        let profile = match to {
            Target::Session(place, _) | Target::Thread(place) => place.profile,
            Target::Caller(_) => self.library.profile.id,
        };
        let mut profiles = self.library.profiles.iter();
        let profile = profiles.find(|item| item.id == profile);
        let tuning = profile.and_then(|profile| profile.tuning.as_ref());
        self.desktop.crew.fit(tuning)
    }

    fn addressed(
        &mut self,
        to: &Target,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<Sheet>> {
        let (place, session) = match to {
            Target::Session(place, session) => (*place, Some(*session)),
            Target::Thread(place) => (*place, None),
            Target::Caller(name) => {
                let thread = self.library.thread_of(name);
                (self.library.place(thread), None)
            }
        };
        if place.profile != self.library.profile.id {
            return self.abroad(place, session, window, cx);
        }
        let session = session.or_else(|| self.library.add_session(place.thread, None))?;
        self.sheet(place.thread, session, window, cx)
    }

    fn abroad(
        &mut self,
        place: Place,
        session: Option<Uuid>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<Sheet>> {
        if let Some(sheet) = session.and_then(|session| self.known(session, cx)) {
            return Some(sheet);
        }
        let store = &self.library.store;
        let mut profiles = self.library.profiles.iter();
        let profile = profiles.find(|profile| profile.id == place.profile)?;
        let threads = store.threads(place.profile).ok()?;
        let thread = threads.iter().find(|thread| thread.id == place.thread)?;
        let head = match session {
            Some(session) => {
                let mut heads = store.sessions(place).ok()?.into_iter();
                heads.find(|head| head.id == session)?
            }
            None => Head::new(None),
        };
        let sheet = cx.new(|cx| Sheet::new(&self.desktop, profile, thread, head, window, cx));
        self.berth(&sheet, window, cx);
        Some(sheet)
    }

    fn present(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        if self.scope == Scope::Whole {
            window.activate_window();
            self.go(spot, window, cx);
        } else {
            self.launch(Scope::Whole, spot, cx);
        }
    }
}
