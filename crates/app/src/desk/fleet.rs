use std::collections::{HashMap, HashSet};

use about_core::store::Place;
use gpui_kit::*;
use uuid::Uuid;

use super::scope::Scope;
use super::{Desk, Sign};
use crate::session::Sheet;

pub enum Fresh {
    Shelf(Place, EntityId),
    Profiles(EntityId),
}

impl EventEmitter<Fresh> for Fleet {}

struct Berth {
    sheet: Entity<Sheet>,
    owner: EntityId,
    sign: Sign,
    _heard: Subscription,
}

#[derive(Clone)]
pub struct Deck {
    pub desk: WeakEntity<Desk>,
    pub window: AnyWindowHandle,
    pub scope: Scope,
    pub shown: Option<Uuid>,
}

#[derive(Default)]
pub struct Fleet {
    berths: HashMap<Uuid, Berth>,
    decks: HashMap<EntityId, Deck>,
    unseen: HashSet<Uuid>,
    queue: Vec<(Uuid, String)>,
}

impl Fleet {
    pub fn sheet(&self, session: Uuid) -> Option<Entity<Sheet>> {
        self.berths.get(&session).map(|berth| berth.sheet.clone())
    }

    pub fn sheets(&self) -> Vec<Entity<Sheet>> {
        let berths = self.berths.values();
        berths.map(|berth| berth.sheet.clone()).collect()
    }

    pub fn decks(&self) -> Vec<Deck> {
        self.decks.values().cloned().collect()
    }

    pub fn owns(&self, desk: EntityId, session: Uuid) -> bool {
        let berth = self.berths.get(&session);
        berth.is_some_and(|berth| berth.owner == desk)
    }

    pub fn berth(
        &mut self,
        session: Uuid,
        sheet: Entity<Sheet>,
        owner: EntityId,
        heard: Subscription,
    ) {
        let berth = Berth {
            sheet,
            owner,
            sign: Sign::Quiet,
            _heard: heard,
        };
        self.berths.insert(session, berth);
    }

    pub fn drop_sheet(&mut self, session: Uuid) {
        self.berths.remove(&session);
        self.unseen.remove(&session);
        self.queue.retain(|(id, _)| *id != session);
    }

    pub fn queue(&self) -> &[(Uuid, String)] {
        &self.queue
    }

    pub fn enlist(&mut self, id: EntityId, deck: Deck) {
        self.decks.insert(id, deck);
    }

    pub fn show(&mut self, desk: EntityId, session: Option<Uuid>) {
        if let Some(deck) = self.decks.get_mut(&desk) {
            deck.shown = session;
        }
    }

    pub fn showing(&self, session: Uuid, except: EntityId) -> Option<Deck> {
        let mut others = self.decks.iter().filter(|(id, _)| **id != except);
        others
            .find(|(_, deck)| deck.shown == Some(session))
            .map(|(_, deck)| deck.clone())
    }

    pub fn deck(&self, scope: Scope) -> Option<Deck> {
        let mut decks = self.decks.values();
        decks.find(|deck| deck.scope == scope).cloned()
    }

    pub fn host(&self) -> Option<Deck> {
        let any = || self.decks.values().next().cloned();
        self.deck(Scope::Whole).or_else(any)
    }

    pub fn retire(&mut self, desk: EntityId) -> (Vec<(Uuid, Entity<Sheet>)>, Option<Deck>) {
        self.decks.remove(&desk);
        let left = self.berths.iter().filter(|(_, berth)| berth.owner == desk);
        let left = left.map(|(id, berth)| (*id, berth.sheet.clone()));
        (left.collect(), self.host())
    }

    pub fn unseen(&self, session: Uuid) -> bool {
        self.unseen.contains(&session)
    }

    pub fn mark(&mut self, session: Uuid, seen: bool) {
        if seen {
            self.unseen.remove(&session);
        } else {
            self.unseen.insert(session);
        }
    }

    pub fn signal(&mut self, session: Uuid, sign: Sign, asks: Vec<String>, cx: &mut Context<Self>) {
        let Some(berth) = self.berths.get_mut(&session) else {
            return;
        };
        let before = self.queue.len();
        self.queue
            .retain(|(id, ask)| *id != session || asks.contains(ask));
        let mut changed = self.queue.len() != before || berth.sign != sign;
        berth.sign = sign;
        for ask in asks {
            let entry = (session, ask);
            if !self.queue.contains(&entry) {
                self.queue.push(entry);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }
}
