use std::collections::{HashMap, HashSet};

use about_core::store::Place;
use about_infra::os::{Bar, Flag, Seal};
use gpui_kit::*;
use uuid::Uuid;

use super::scope::Scope;
use super::{Desk, Sign};
use crate::session::Sheet;

pub enum Fresh {
    Shelf(Place, EntityId),
    Profiles(EntityId),
    Asked(Uuid),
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
    missed: HashSet<Uuid>,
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
        let before = self.berths.get(&session);
        let sign = before.map_or(Sign::Quiet, |berth| berth.sign);
        let berth = Berth {
            sheet,
            owner,
            sign,
            _heard: heard,
        };
        self.berths.insert(session, berth);
    }

    pub fn drop_sheet(&mut self, session: Uuid, cx: &mut Context<Self>) {
        self.berths.remove(&session);
        self.unseen.remove(&session);
        self.missed.remove(&session);
        self.queue.retain(|(id, _)| *id != session);
        cx.notify();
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

    pub fn mark(&mut self, session: Uuid, seen: bool, cx: &mut Context<Self>) {
        let changed = if seen {
            self.missed.remove(&session) | self.unseen.remove(&session)
        } else {
            self.unseen.insert(session)
        };
        if changed {
            cx.notify();
        }
    }

    pub fn miss(&mut self, session: Uuid, cx: &mut Context<Self>) {
        if self.missed.insert(session) {
            cx.notify();
        }
    }

    pub fn greet(&mut self, desk: EntityId, cx: &mut Context<Self>) {
        let before = self.missed.len();
        let berths = &self.berths;
        self.missed.retain(|session| {
            let berth = berths.get(session);
            berth.is_some_and(|berth| berth.owner != desk)
        });
        if self.missed.len() != before {
            cx.notify();
        }
    }

    pub fn flag(&self) -> Flag {
        let any = |sign| self.berths.values().any(|berth| berth.sign == sign);
        let bar = if any(Sign::Working) {
            Bar::Working
        } else if any(Sign::Paused) {
            Bar::Paused
        } else {
            Bar::Empty
        };
        let seal = match self.queue.len() {
            0 if self.unseen.is_empty() && self.missed.is_empty() => Seal::Bare,
            0 => Seal::Fresh,
            count => Seal::Asks(count),
        };
        Flag { bar, seal }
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
                cx.emit(Fresh::Asked(session));
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }
}
