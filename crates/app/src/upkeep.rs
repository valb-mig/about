use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use about_core::store::Store;
use about_core::update::{Asset, Marks, Release, Slip, Supply, Version, Way};
use gpui_kit::*;

const EVERY: Duration = Duration::from_secs(4 * 60 * 60);
const TICK: Duration = Duration::from_millis(200);

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Fresh,
    Pull(u64),
    Ready(PathBuf),
    Swap,
    Fail(Slip),
}

pub struct Landed;

pub struct Upkeep {
    supply: Arc<dyn Supply>,
    store: Rc<dyn Store>,
    marks: Marks,
    pub now: Version,
    pub state: State,
    pub release: Option<Release>,
    pub news: Option<Release>,
    pub told: bool,
    hidden: bool,
    halted: Arc<AtomicBool>,
    work: Vec<Task<()>>,
    _watch: Task<()>,
}

struct Held(Entity<Upkeep>);

impl Global for Held {}

impl EventEmitter<Landed> for Upkeep {}

impl Upkeep {
    pub fn install(supply: Arc<dyn Supply>, store: Rc<dyn Store>, now: &str, cx: &mut App) {
        if let Some(now) = Version::read(now) {
            let held = cx.new(|cx| Self::new(supply, store, now, cx));
            cx.set_global(Held(held));
        }
    }

    pub fn held(cx: &App) -> Option<Entity<Self>> {
        cx.try_global::<Held>().map(|held| held.0.clone())
    }

    fn new(
        supply: Arc<dyn Supply>,
        store: Rc<dyn Store>,
        now: Version,
        cx: &mut Context<Self>,
    ) -> Self {
        let marks = store.marks();
        let source = supply.clone();
        let watch = cx.spawn(async move |upkeep, cx| {
            let broom = source.clone();
            cx.background_spawn(async move { broom.sweep() }).await;
            loop {
                let source = source.clone();
                let found = cx.background_spawn(async move { source.releases() }).await;
                let learned = upkeep.update(cx, |upkeep, cx| upkeep.learn(&found, cx));
                if learned.is_err() {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
        });
        let mut upkeep = Self {
            supply,
            store,
            marks,
            now,
            state: State::Idle,
            release: None,
            news: None,
            told: false,
            hidden: false,
            halted: Arc::default(),
            work: Vec::new(),
            _watch: watch,
        };
        if !upkeep.renewed() {
            upkeep.settle();
        }
        upkeep
    }

    fn renewed(&self) -> bool {
        self.marks.ran.is_some_and(|ran| ran < self.now)
    }

    fn settle(&mut self) {
        if self.marks.ran != Some(self.now) {
            self.marks.ran = Some(self.now);
            self.store.save_marks(&self.marks).ok();
        }
    }

    fn learn(&mut self, found: &[Release], cx: &mut Context<Self>) {
        if self.renewed()
            && let Some(own) = found.iter().find(|release| release.version == self.now)
        {
            if own.notes.is_empty() {
                self.settle();
            } else {
                self.news = Some(own.clone());
            }
        }
        let next = found.iter().filter(|release| release.version > self.now);
        let next = next.max_by_key(|release| release.version);
        let resting = matches!(self.state, State::Idle | State::Fresh | State::Fail(_));
        if let Some(next) = next.filter(|_| resting)
            && self.release.as_ref() != Some(next)
        {
            self.hidden = self.marks.later == Some(next.version);
            self.release = Some(next.clone());
            self.state = State::Fresh;
        }
        cx.notify();
    }

    pub fn way(&self) -> Way {
        self.supply.way()
    }

    pub fn waits(&self) -> Option<Version> {
        let release = self.release.as_ref().filter(|_| self.hidden)?;
        Some(release.version)
    }

    pub fn offer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|_| !self.hidden)
    }

    pub fn asset(&self) -> Option<&Asset> {
        match self.way() {
            Way::Own(name) => self.release.as_ref()?.asset(name),
            _ => None,
        }
    }

    pub fn show(&mut self, cx: &mut Context<Self>) {
        self.hidden = false;
        cx.notify();
    }

    pub fn tell(&mut self, cx: &mut Context<Self>) {
        self.told = !self.told;
        cx.notify();
    }

    pub fn later(&mut self, cx: &mut Context<Self>) {
        self.hidden = true;
        self.marks.later = self.release.as_ref().map(|release| release.version);
        self.store.save_marks(&self.marks).ok();
        cx.notify();
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        self.news = None;
        self.settle();
        cx.notify();
    }

    pub fn pull(&mut self, cx: &mut Context<Self>) {
        if matches!(self.state, State::Pull(_) | State::Swap) {
            return;
        }
        let Some(asset) = self.asset().cloned() else {
            self.state = State::Fail(Slip::Fetch);
            return cx.notify();
        };
        self.halted = Arc::default();
        self.state = State::Pull(0);
        let (supply, halted) = (self.supply.clone(), self.halted.clone());
        let done = Arc::new(AtomicU64::new(0));
        let count = done.clone();
        let work = cx.background_spawn(async move {
            let told = move |size| count.store(size, Ordering::Relaxed);
            supply.fetch(&asset, &told, &halted)
        });
        let pull = cx.spawn(async move |upkeep, cx| {
            let got = work.await;
            let landed = upkeep.update(cx, |upkeep, cx| {
                upkeep.state = match got {
                    Ok(file) => State::Ready(file),
                    Err(Slip::Halted) => State::Fresh,
                    Err(slip) => State::Fail(slip),
                };
                if matches!(upkeep.state, State::Ready(_)) {
                    cx.emit(Landed);
                }
                cx.notify();
            });
            landed.ok();
        });
        let tick = cx.spawn(async move |upkeep, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let going = upkeep.update(cx, |upkeep, cx| {
                    let going = matches!(upkeep.state, State::Pull(_));
                    if going {
                        upkeep.state = State::Pull(done.load(Ordering::Relaxed));
                        cx.notify();
                    }
                    going
                });
                if !going.unwrap_or(false) {
                    return;
                }
            }
        });
        self.work = vec![pull, tick];
        cx.notify();
    }

    pub fn stop(&mut self) {
        self.halted.store(true, Ordering::Relaxed);
    }

    pub fn swap(&mut self, cx: &mut Context<Self>) {
        let State::Ready(file) = std::mem::replace(&mut self.state, State::Swap) else {
            return;
        };
        let supply = self.supply.clone();
        let work = cx.background_spawn(async move { supply.apply(&file) });
        self.work = vec![cx.spawn(async move |upkeep, cx| {
            let done = work.await;
            let left = upkeep.update(cx, |upkeep, cx| match done {
                Ok(()) => cx.quit(),
                Err(slip) => {
                    upkeep.state = State::Fail(slip);
                    cx.notify();
                }
            });
            left.ok();
        })];
        cx.notify();
    }
}
