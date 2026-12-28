use std::collections::{HashMap, HashSet};
use std::future::ready;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use about_core::agent::{
    Agent, Ask, Brief, Call, Crew, Event, Face, Fault, Load, Mode, News, Start, Step, Talk, Tuning,
};
use about_core::attached::{Attached, add};
use about_core::context::{Context as Note, brief};
use about_core::image::{captioned, mentions};
use about_core::place::linked;
use about_core::profile::Profile;
use about_core::session::{
    Errand, Head, Link, Origin, Session, State, Topic, Turn, Voice, recall, topics,
};
use about_core::store::{Place, Store};
use about_core::thread::Thread;
use gpui_kit::base::async_util::unbounded;
use gpui_kit::base::input::Paste;
use gpui_kit::component::input::{InputEvent, TextareaState};
use gpui_kit::component::text::TextViewState;
use gpui_kit::*;
use uuid::Uuid;

use super::field::Field;
use super::gaze::Gaze;
use super::post::Wait;
use super::request::Sight;
use super::topic::{Answer, blank};
use super::trail::Trail;
use crate::theme;
use crate::ui::{self, Verdict};

pub const CONTEXT: &str = "Sheet";
const PAUSE: Duration = Duration::from_millis(500);
const GRACE: Duration = Duration::from_secs(1);
const BLANK_ROWS: usize = 6;
const ROWS: usize = 3;
pub const NEWEST: usize = 1;
pub const REST: usize = NEWEST + 1;
pub const BREATH: Pixels = px(16.);
const OVERDRAW: Pixels = px(600.);
const BLANK: &str = "Escreva o que você quer pensar ou construir";
const APART: &str = "Pergunte à parte";
const MORE: &str = "Abrir um tópico novo";
pub const ROW: f32 = 30.;

actions!(sheet, [Stop]);

pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Stop, Some(CONTEXT)),
        KeyBinding::new("ctrl-v", Paste, Some(CONTEXT)),
    ]);
}

pub enum Noted {
    Call(Call),
    Judged(Uuid, Verdict),
    Branch(Uuid, String),
    Migrate,
    Fork(usize),
    Trunk,
    Look(Vec<PathBuf>, usize),
    Detach(PathBuf),
    Changed,
    Ended,
}

impl EventEmitter<Noted> for Sheet {}

#[derive(Clone)]
pub struct Desktop {
    pub crew: Crew,
    pub store: Rc<dyn Store>,
    pub home: PathBuf,
}

pub struct Sheet {
    pub(super) session: Session,
    pub(super) replies: Vec<Option<Entity<TextViewState>>>,
    pub(super) open: Option<usize>,
    pub(super) asides: HashMap<usize, Entity<TextViewState>>,
    pub(super) pictures: Vec<Vec<PathBuf>>,
    pub(super) crew: Crew,
    pub(super) folder: PathBuf,
    pub(super) compose: Entity<TextareaState>,
    pub(super) room: Size<Pixels>,
    zoom: u16,
    pub(super) scroll: ListState,
    pub(super) topics: Vec<Topic>,
    pub(super) chosen: Option<Uuid>,
    pub(super) trail: Trail,
    pub(super) gaze: Gaze,
    pub(super) fresh_from: usize,
    pub(super) peeking: bool,
    pub(super) answers: HashMap<Uuid, Answer>,
    pub(super) revealing: bool,
    pub(super) sight: Sight,
    pub(super) pressed: bool,
    pub(super) landing: bool,
    composing: bool,
    pub(super) reading: HashSet<String>,
    pub(super) loss: Option<String>,
    pub(super) focus: FocusHandle,
    store: Rc<dyn Store>,
    home: PathBuf,
    place: Place,
    head: Head,
    pub trunk: Option<String>,
    saved: usize,
    shared: Vec<PathBuf>,
    attached: Attached,
    pasted: Vec<PathBuf>,
    told: Attached,
    pub(super) contexts: Vec<Note>,
    pub(super) editing: Option<(Uuid, Entity<TextareaState>)>,
    news: Vec<String>,
    pub(super) waits: Vec<Wait>,
    talk: Option<Box<dyn Talk>>,
    listen: Option<Task<()>>,
    fresh: Option<String>,
    jotting: Option<Task<()>>,
    holding: Option<Task<()>>,
    pub(super) tuning: Tuning,
    manner: String,
    inherit: bool,
    opened: Option<Brief>,
    rows: (usize, usize),
    moving: bool,
    _typing: Subscription,
}

impl Sheet {
    pub fn new(
        desktop: &Desktop,
        profile: &Profile,
        thread: &Thread,
        head: Head,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let place = Place {
            profile: profile.id,
            thread: thread.id,
        };
        let tuning = desktop
            .crew
            .fit(head.tuning.as_ref().or(profile.tuning.as_ref()));
        let (turns, loss) = match desktop.store.turns(place, head.id) {
            Ok(turns) => (turns, None),
            Err(loss) => (Vec::new(), Some(loss.to_string())),
        };
        let hint = match (turns.is_empty(), &head.origin) {
            (true, None) => BLANK,
            (true, Some(_)) => APART,
            (false, _) => MORE,
        };
        let draft = desktop.store.draft(place, head.id, None);
        let (compose, typing) = Self::field(hint, draft, window, cx);
        cx.on_app_quit(|sheet, cx| {
            sheet.leave(cx);
            ready(())
        })
        .detach();
        let scroll = ListState::new(1, ListAlignment::Top, OVERDRAW);
        let mut sheet = Self {
            saved: turns.len(),
            session: Session::restore(turns, head.queue.clone(), head.left.clone()),
            replies: Vec::new(),
            open: None,
            asides: HashMap::new(),
            pictures: Vec::new(),
            tuning,
            manner: profile.manner.clone(),
            inherit: profile.inherit,
            opened: None,
            crew: desktop.crew.clone(),
            store: desktop.store.clone(),
            home: desktop.home.clone(),
            folder: desktop.home.clone(),
            shared: Vec::new(),
            attached: Attached::default(),
            pasted: desktop.store.pasted(place, head.id).unwrap_or_default(),
            told: Attached::default(),
            contexts: desktop.store.contexts(place).unwrap_or_default(),
            editing: None,
            news: Vec::new(),
            waits: Vec::new(),
            talk: None,
            listen: None,
            fresh: None,
            jotting: None,
            holding: None,
            place,
            head,
            trunk: None,
            loss,
            focus: cx.focus_handle(),
            compose,
            rows: (0, 0),
            room: Size::default(),
            zoom: theme::zoom(cx),
            trail: Trail::over(&scroll),
            gaze: Gaze::default(),
            scroll,
            topics: Vec::new(),
            chosen: None,
            fresh_from: usize::MAX,
            peeking: false,
            answers: HashMap::new(),
            moving: false,
            revealing: false,
            sight: Sight::default(),
            pressed: false,
            landing: false,
            composing: false,
            reading: HashSet::new(),
            _typing: typing,
        };
        if sheet.head.trunk.is_some() && sheet.head.root().is_none() {
            sheet.news.push(recall(sheet.session.turns(), ""));
        }
        sheet.settle(thread);
        sheet.mirror(cx);
        sheet.fresh_from = sheet.session.turns().len();
        sheet.land();
        sheet
    }

    fn field(
        hint: &'static str,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<TextareaState>, Subscription) {
        let compose = Field {
            label: "Escrever na sessão",
            hint,
            text,
            rows: (ROWS, BLANK_ROWS),
        }
        .open(window, cx);
        let typing = cx.subscribe_in(
            &compose,
            window,
            |sheet, _, event, window, cx| match event {
                InputEvent::PressEnter {
                    secondary: true, ..
                } => sheet.submit(window, cx),
                InputEvent::Change => {
                    sheet.jot(cx);
                    cx.notify();
                }
                _ => {}
            },
        );
        (compose, typing)
    }

    pub fn rehome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.save_draft(cx);
        let text = self.compose.read(cx).value().to_string();
        let hint = if self.started() { MORE } else { BLANK };
        (self.compose, self._typing) = Self::field(hint, text, window, cx);
        self.answers.clear();
        self.editing = None;
        self.rows = (0, 0);
        cx.notify();
    }

    pub(super) fn shown(&self) -> Option<Uuid> {
        let known = |id: &Uuid| self.session.began(*id) || self.session.queued(*id);
        let first = self.topics.first().map(|topic| topic.id);
        let waiting = self.session.queue().front();
        let waiting = waiting.filter(|_| self.session.turns().is_empty());
        let first = first.or(waiting.map(|queued| queued.topic));
        self.chosen.filter(known).or(first)
    }

    pub fn visit(&mut self, topic: Option<Uuid>, window: &mut Window, cx: &mut Context<Self>) {
        if topic.is_some() {
            self.pick(topic);
        }
        self.compose(topic.is_none(), window, cx);
    }

    fn pick(&mut self, topic: Option<Uuid>) -> bool {
        let before = self.shown();
        self.chosen = topic;
        let changed = self.shown() != before;
        if changed && self.scroll.item_count() > NEWEST {
            self.scroll.splice(NEWEST..NEWEST + 1, 1);
            self.land();
            self.fresh_from = self.session.turns().len();
        }
        changed
    }

    pub(super) fn drafted(&self, topic: Uuid, cx: &App) -> bool {
        let answer = self.answers.get(&topic);
        answer.is_some_and(|answer| !blank(&answer.input, cx))
    }

    pub fn settled(&self) -> &[Turn] {
        self.session.settled()
    }

    pub fn state(&self) -> &State {
        self.session.state()
    }

    pub fn busy(&self) -> bool {
        let working = matches!(self.state(), State::Working(_) | State::Waiting(_));
        working || self.errands().iter().any(Errand::running)
    }

    pub fn errands(&self) -> &[Errand] {
        self.session.errands()
    }

    pub(super) fn agent(&self) -> &Rc<dyn Agent> {
        self.crew.named(&self.tuning.agent)
    }

    pub(super) fn face(&self, agent: Option<&str>) -> Face {
        self.crew.named(agent.unwrap_or_default()).face()
    }

    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    pub fn head(&self) -> &Head {
        &self.head
    }

    pub fn profile(&self) -> Uuid {
        self.place.profile
    }

    pub fn blank(&self, cx: &App) -> bool {
        !self.started() && blank(&self.compose, cx)
    }

    pub fn revise(&mut self, head: &Head) {
        self.head.title.clone_from(&head.title);
        self.head.folder = head.folder;
    }

    pub fn tune(&mut self, tuning: Tuning, cx: &mut Context<Self>) {
        self.head.tuning = Some(tuning.clone());
        self.tuning = tuning;
        if !self.session.turns().is_empty() {
            let kept = self.store.save_session(self.place, &self.head);
            self.loss = kept.err().map(|loss| loss.to_string());
        }
        cx.emit(Noted::Changed);
        cx.notify();
    }

    pub fn settle(&mut self, thread: &Thread) {
        self.shared.clone_from(&thread.attached);
        self.gather();
    }

    pub(super) fn shared(&self) -> &[PathBuf] {
        &self.shared
    }

    pub(super) fn own(&self) -> &[PathBuf] {
        &self.head.attached
    }

    pub(super) fn around(&self) -> Vec<PathBuf> {
        let mut paths = self.shared.clone();
        if self.attached.root().is_none() {
            paths.push(self.home.clone());
        }
        paths
    }

    pub fn take(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        for path in paths {
            add(&mut self.head.attached, path);
        }
        self.kept(cx);
    }

    pub(super) fn detach(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.own().iter().any(|item| item == path) {
            self.head.attached.retain(|item| item != path);
        } else {
            add(&mut self.head.hidden, path.to_owned());
        }
        self.kept(cx);
    }

    fn kept(&mut self, cx: &mut Context<Self>) {
        self.gather();
        if self.head.excerpt.is_some() {
            let kept = self.store.save_session(self.place, &self.head);
            self.loss = kept.err().map(|loss| loss.to_string());
        }
        cx.emit(Noted::Changed);
        cx.notify();
    }

    fn gather(&mut self) {
        self.attached = Attached::gather(&self.head.attached, &self.shared);
        self.folder = self.attached.root().unwrap_or(&self.home).to_owned();
    }

    fn homeless(&self) -> bool {
        self.folder == self.home
    }

    fn guarded(&self) -> bool {
        self.homeless() && !(self.head.warned && self.tuning.mode == Mode::Auto)
    }

    pub(super) fn warning(&self) -> bool {
        self.homeless() && !self.head.warned
    }

    pub(super) fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.head.warned = true;
        self.kept(cx);
        self.settle_focus(window, cx);
    }

    pub fn place(&self) -> Place {
        self.place
    }

    pub fn topic_now(&self) -> Uuid {
        let last = self.session.turns().last();
        last.map_or(self.head.id, |turn| turn.topic)
    }

    pub fn share(&mut self, contexts: &[Note], cx: &mut Context<Self>) {
        contexts.clone_into(&mut self.contexts);
        cx.notify();
    }

    pub fn uses(&self, context: Uuid) -> bool {
        self.head.contexts.contains(&context)
    }

    pub fn toggle(&mut self, context: Uuid, on: bool, cx: &mut Context<Self>) {
        self.head.contexts.retain(|id| *id != context);
        if on {
            self.head.contexts.push(context);
        }
        self.kept(cx);
    }

    pub fn learn(&mut self, news: String, cx: &mut Context<Self>) {
        self.news.push(news);
        self.editing = None;
        cx.notify();
    }

    pub(super) fn judge(
        &mut self,
        context: Uuid,
        verdict: Verdict,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if verdict != Verdict::Edit {
            cx.emit(Noted::Judged(context, verdict));
            return;
        }
        let found = self.contexts.iter().find(|item| item.id == context);
        if let Some(proposal) = found.and_then(|item| item.proposal.clone()) {
            let input = Field::note(proposal.text).open(window, cx);
            input.update(cx, |input, cx| input.focus(window, cx));
            self.editing = Some((context, input));
            cx.notify();
        }
    }

    pub fn tell(&mut self, call: &Call, text: &str) {
        if let Some(Err(fault)) = self.talk.as_mut().map(|talk| talk.tell(&call.id, text)) {
            self.session.fail(fault.to_string());
        }
    }

    pub fn refocus(sheet: &Entity<Self>, window: &mut Window, cx: &mut App) {
        sheet.update(cx, |sheet, cx| sheet.settle_focus(window, cx));
    }

    pub(super) fn settle_focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.composing() {
            self.compose
                .update(cx, |compose, cx| compose.focus(window, cx));
        } else {
            self.focus.focus(window, cx);
        }
    }

    pub fn composing(&self) -> bool {
        self.composing || !self.started()
    }

    pub fn started(&self) -> bool {
        !self.session.turns().is_empty() || !self.session.queue().is_empty()
    }

    pub fn compose(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.composing = open;
        self.settle_focus(window, cx);
        cx.notify();
    }

    pub(super) fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.compose.read(cx).value();
        if text.trim().is_empty() {
            return;
        }
        if !self.stow(&text, cx) {
            return;
        }
        self.release(cx);
        let Some(topic) = self.session.hold(&text, None) else {
            return;
        };
        self.compose.update(cx, |compose, cx| {
            compose.set_value("", window, cx);
            compose.set_placeholder(MORE, window, cx);
        });
        self.save_draft(cx);
        self.compose(false, window, cx);
        if self.session.free() {
            self.pick(Some(topic));
        }
        self.rise();
        self.hold(cx);
    }

    pub(super) fn hold(&mut self, cx: &mut Context<Self>) {
        self.mirror(cx);
        self.holding = Some(cx.spawn(async move |sheet, cx| {
            cx.background_executor().timer(GRACE).await;
            sheet.update(cx, |sheet, cx| sheet.release(cx)).ok();
        }));
        cx.notify();
    }

    pub(super) fn release(&mut self, cx: &mut Context<Self>) {
        self.holding = None;
        if self.session.held().is_none() {
            return;
        }
        let here = self.shown().filter(|_| !self.composing());
        let here = here.is_some_and(|topic| self.session.holding(topic));
        let ready = self.session.release();
        if here && ready.is_some() {
            self.send(ready, cx);
        } else {
            self.head.warned |= self.homeless();
            self.deliver(ready, cx);
            self.keep(cx);
        }
        cx.notify();
    }

    pub(super) fn withdraw(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(queued) = self.session.withdraw(index) else {
            return;
        };
        if self.session.held().is_none() {
            self.holding = None;
        }
        let topic = Some(queued.topic).filter(|topic| self.session.began(*topic));
        let field = match topic {
            Some(topic) => {
                self.pick(Some(topic));
                self.editor(topic, window, cx);
                self.answers.get_mut(&topic).map(|answer| {
                    answer.fresh = true;
                    answer.grown.set(true);
                    answer.input.clone()
                })
            }
            None => None,
        };
        self.composing = field.is_none();
        let hint = if self.started() { MORE } else { BLANK };
        self.compose
            .update(cx, |compose, cx| compose.set_placeholder(hint, window, cx));
        let field = field.unwrap_or_else(|| self.compose.clone());
        field.update(cx, |field, cx| {
            let text = match field.value().trim() {
                "" => queued.text,
                written => format!("{}\n\n{written}", queued.text),
            };
            field.set_value("", window, cx);
            field.insert(text, window, cx);
            field.focus(window, cx);
        });
        self.save_draft(cx);
        self.mirror(cx);
        cx.notify();
    }

    pub(super) fn send(&mut self, ready: Option<String>, cx: &mut Context<Self>) {
        self.head.warned |= self.homeless();
        self.moving = true;
        self.deliver(ready, cx);
        self.moving = false;
        self.keep(cx);
        self.trail.start();
        self.gaze.aim(self.session.turns().len().saturating_sub(1));
    }

    pub(super) fn deliver(&mut self, text: Option<String>, cx: &mut Context<Self>) {
        let Some(text) = text else { return };
        let text = self.hand_over(text);
        let (notes, known) = brief(&self.contexts, &self.head.contexts, &self.head.known);
        let mut parts = std::mem::take(&mut self.news);
        if self.session.turns().len() == 1 {
            parts.extend(self.head.origin.as_ref().map(Origin::intro));
            parts.extend(self.inherited());
        }
        parts.extend(notes);
        parts.push(self.attached.notice(&self.told, &text));
        let text = parts.join("\n\n");
        if known != self.head.known {
            self.head.known = known;
            self.kept(cx);
        }
        self.told.clone_from(&self.attached);
        let sent = self.reach(cx).and_then(|talk| talk.send(&text));
        if let Err(fault) = sent {
            self.talk = None;
            self.session.fail(fault.to_string());
        }
        self.mirror(cx);
    }

    fn reach(&mut self, cx: &mut Context<Self>) -> Result<&mut Box<dyn Talk>, Fault> {
        let known = self.head.link.as_ref().map(|link| link.id.clone());
        let origin = self.head.origin.as_ref();
        let origin = origin.and_then(|origin| origin.link.as_ref());
        let origin = origin.or(self.head.seed.as_ref());
        let origin = origin.map(|link| link.id.clone());
        let brief = Brief {
            start: match (&known, origin) {
                (Some(_), _) => Start::Resume,
                (None, Some(from)) => Start::Fork {
                    from,
                    mark: self
                        .head
                        .trunk
                        .as_ref()
                        .and_then(|trunk| trunk.mark.clone()),
                },
                (None, None) => Start::New,
            },
            session: known.clone().unwrap_or_else(|| Uuid::now_v7().to_string()),
            folder: self.folder.clone(),
            reach: self.attached.reach(),
            guarded: self.guarded(),
            tuning: self.tuning.clone(),
            manner: self.manner.clone(),
            inherit: self.inherit,
        };
        if !self
            .opened
            .as_ref()
            .is_some_and(|opened| opened.suits(&brief))
        {
            self.talk = None;
            self.session.cut();
        }
        if self.talk.is_none() {
            let (sender, events) = unbounded();
            let sink = Box::new(move |event| {
                sender.try_send(event).ok();
            });
            self.talk = Some(self.agent().open(&brief, sink)?);
            self.session.lead(&brief.tuning);
            self.head.load.size = self.store.room(&brief.tuning).unwrap_or_default();
            self.fresh = known.is_none().then(|| brief.session.clone());
            self.opened = Some(brief);
            self.listen = Some(cx.spawn(async move |sheet, cx| {
                while let Ok(first) = events.recv().await {
                    let mut batch = vec![first];
                    while let Ok(event) = events.try_recv() {
                        batch.push(event);
                    }
                    if sheet.update(cx, |sheet, cx| sheet.hear(batch, cx)).is_err() {
                        break;
                    }
                }
            }));
        }
        self.talk
            .as_mut()
            .ok_or_else(|| Fault::Broken("sem agente".to_owned()))
    }

    fn hear(&mut self, events: Vec<Event>, cx: &mut Context<Self>) {
        let busy = !self.session.idle();
        for event in events {
            let lost = event == Event::Lost;
            if matches!(event, Event::Ask(_)) {
                let first = self.topics.first().map(|topic| topic.id);
                self.revealing = self.shown() == first;
            }
            if let (Event::Named(id), Some(fresh)) = (&event, &mut self.fresh) {
                fresh.clone_from(id);
            }
            match event {
                Event::Closed => self.talk = None,
                Event::Lost => {
                    self.talk = None;
                    self.forget();
                }
                Event::Used(used) => self.head.load.spend(used),
                Event::Room(size) => self.widen(size),
                Event::Full => {
                    self.head.load.full = true;
                    self.kept(cx);
                }
                Event::Failed(_) => {}
                _ if self.fresh.is_some() => {
                    let agent = self.session.agent().unwrap_or_default().to_owned();
                    let link = self.fresh.take().map(|id| Link { agent, id });
                    self.head.link = link;
                    self.kept(cx);
                }
                _ => {}
            }
            match &event {
                Event::Call(call) => cx.emit(Noted::Call(call.clone())),
                Event::Ask(ask) | Event::Errand(_, News::Ask(ask)) if self.covered(ask) => {
                    self.reply(&ask.id, true);
                    continue;
                }
                _ => {}
            }
            let ready = self.session.apply(event);
            self.deliver(ready, cx);
            if lost {
                break;
            }
        }
        self.mirror(cx);
        if busy && self.session.idle() {
            let answer = self.shown().and_then(|topic| self.answers.get(&topic));
            if let Some(answer) = answer.filter(|_| self.trail.on) {
                answer.grown.set(true);
            }
            cx.emit(Noted::Ended);
        }
        cx.notify();
    }

    fn widen(&mut self, size: u64) {
        self.head.load.size = size;
        let brief = self.opened.as_ref();
        let saved = brief.map(|brief| self.store.save_room(&brief.tuning, size));
        if let Some(Err(loss)) = saved {
            self.loss = Some(loss.to_string());
        }
    }

    fn hand_over(&mut self, text: String) -> String {
        let foreign = |link: &Link| link.agent != self.tuning.agent;
        if self.head.root().is_some_and(foreign) {
            self.forget();
            let turns = self.session.turns();
            let past = match turns.split_last() {
                Some((last, past)) if last.voice == Voice::User => past,
                _ => turns,
            };
            return recall(past, &text);
        }
        let origin = self.head.origin.as_ref();
        let origin = origin.and_then(|origin| origin.link.as_ref());
        if self.head.link.is_none() && origin.is_some_and(foreign) {
            self.remember();
        }
        text
    }

    fn forget(&mut self) {
        self.head.link = None;
        self.head.seed = None;
        self.head.load = Load::default();
        self.told = Attached::default();
        self.head.known.clear();
        self.remember();
    }

    fn remember(&mut self) {
        let Some(origin) = &mut self.head.origin else {
            return;
        };
        origin.link = None;
        let session = origin.session;
        let past = self.store.turns(self.place, session);
        let past = past.unwrap_or_default();
        if !past.is_empty() {
            self.news.push(recall(&past, ""));
        }
    }

    fn inherited(&self) -> Option<String> {
        let turns = self.store.turns(self.place, self.head.after?).ok()?;
        let answered = turns.iter().rposition(|turn| turn.voice == Voice::Agent)?;
        Some(recall(&turns[..=answered], ""))
    }

    pub fn unanswered(&self) -> &str {
        let last = self.session.turns().last();
        let last = last.filter(|turn| turn.voice == Voice::User && self.session.idle());
        last.map_or("", |turn| &turn.text)
    }

    pub fn branches(&self) -> bool {
        let root = match self.head.trunk {
            Some(_) => self.head.link.as_ref(),
            None => self.head.root(),
        };
        root.is_some() && self.head.origin.is_none()
    }

    pub(super) fn draft(&self, topic: Option<Uuid>) -> String {
        self.store.draft(self.place, self.head.id, topic)
    }

    pub(super) fn jot(&mut self, cx: &mut Context<Self>) {
        self.jotting = Some(cx.spawn(async move |sheet, cx| {
            cx.background_executor().timer(PAUSE).await;
            sheet.update(cx, |sheet, cx| sheet.save_draft(cx)).ok();
        }));
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.talk = None;
        self.holding = None;
        self.session.leave();
        self.keep(cx);
        self.save_draft(cx);
        self.sweep(cx);
    }

    pub fn save_draft(&mut self, cx: &mut Context<Self>) {
        self.jotting = None;
        let text = self.compose.read(cx).value();
        let text = if text.trim().is_empty() {
            ""
        } else {
            text.as_ref()
        };
        let bare = self.session.turns().is_empty();
        if bare {
            let waiting = self.session.queue().front();
            self.head
                .sketch(waiting.map_or(text, |queued| &queued.text));
        }
        let sketched = bare && self.head.excerpt.is_some();
        let kept = self
            .store
            .save_draft(self.place, self.head.id, None, text)
            .and_then(|()| match sketched {
                true => self.store.save_session(self.place, &self.head),
                false => Ok(()),
            });
        let answers = self.answers.iter_mut().filter(|(_, answer)| answer.fresh);
        let kept = answers.fold(kept, |kept, (topic, answer)| {
            answer.fresh = false;
            let text = answer.input.read(cx).value();
            let text = if text.trim().is_empty() { "" } else { &text };
            let saved = self
                .store
                .save_draft(self.place, self.head.id, Some(*topic), text);
            kept.and(saved)
        });
        self.loss = kept.err().map(|loss| loss.to_string());
        if sketched {
            cx.emit(Noted::Changed);
        }
    }

    pub(super) fn keep(&mut self, cx: &mut Context<Self>) {
        self.echo();
        let queue = self.session.queue().iter().cloned().collect();
        let queued = std::mem::replace(&mut self.head.queue, queue) != self.head.queue;
        let left = self.session.unfinished();
        let left = std::mem::replace(&mut self.head.left, left) != self.head.left;
        let settled = self.session.settled();
        if settled.len() > self.saved {
            let fresh = &settled[self.saved..];
            fresh.iter().for_each(|turn| self.head.note(turn));
            let kept = self
                .store
                .append(self.place, self.head.id, fresh)
                .map(|()| self.saved = settled.len())
                .and_then(|()| self.store.save_session(self.place, &self.head));
            self.loss = kept.err().map(|loss| loss.to_string());
        } else if queued || left {
            let kept = self.store.save_session(self.place, &self.head);
            self.loss = kept.err().map(|loss| loss.to_string());
        }
        cx.emit(Noted::Changed);
    }

    fn mirror(&mut self, cx: &mut Context<Self>) {
        let last = self.session.turns().len().checked_sub(1);
        let open = last.filter(|_| self.session.speaking());
        let before = std::mem::replace(&mut self.open, open);
        for index in self.replies.len()..self.session.turns().len() {
            let reply = (self.session.turns()[index].voice == Voice::Agent).then(|| {
                let text = self.said(index);
                cx.new(|cx| TextViewState::markdown(&text, cx))
            });
            self.replies.push(reply);
        }
        for index in before.into_iter().chain(last) {
            if let Some(reply) = &self.replies[index] {
                let text = self.said(index);
                reply.update(cx, |reply, cx| reply.set_text(&text, cx));
            }
        }
        if let Some(index) = before.filter(|index| open != Some(*index)) {
            self.trail.fold = self.trail.tail.take().map(|tail| (index, tail));
        }
        self.illustrate();
        self.arrange();
        self.keep(cx);
    }

    fn said(&self, index: usize) -> String {
        let turn = &self.session.turns()[index];
        self.dress(if self.open == Some(index) {
            &turn.text
        } else {
            turn.answer()
        })
    }

    pub(super) fn latest(&self) -> usize {
        let mut turns = self.session.turns().iter();
        turns
            .rposition(|turn| turn.voice == Voice::Agent)
            .unwrap_or_default()
    }

    fn illustrate(&mut self) {
        self.pictures.pop();
        let turns = &self.session.turns()[self.pictures.len()..];
        let found = turns.iter().map(|turn| self.cited(&turn.text));
        let found = found.collect::<Vec<_>>();
        self.pictures.extend(found);
    }

    pub(super) fn cited(&self, text: &str) -> Vec<PathBuf> {
        let names = mentions(text).into_iter();
        let mut paths = Vec::new();
        for path in names.filter_map(|name| self.find(&name, ui::picture)) {
            add(&mut paths, path);
        }
        paths
    }

    fn find(&self, name: &str, fits: fn(&Path) -> bool) -> Option<PathBuf> {
        let path = match name.strip_prefix("~/") {
            Some(rest) => self.home.join(rest),
            None => self.folder.join(name),
        };
        let pasted = self.pasted.iter().find(|path| path.ends_with(name));
        let known = self.attached.named(name).map(Path::to_owned);
        [Some(path), pasted.cloned(), known]
            .into_iter()
            .flatten()
            .find(|path| fits(path))
    }

    pub(super) fn dress(&self, text: &str) -> String {
        linked(&captioned(text), |name| self.find(name, Path::exists))
    }

    pub(super) fn mine(&self) -> Vec<PathBuf> {
        let mut paths = self.head.attached.clone();
        let fresh = self.pictures.iter().flatten();
        let listed =
            |path: &&PathBuf| !self.shared.contains(path) && !self.head.hidden.contains(path);
        for path in fresh.filter(listed) {
            add(&mut paths, path.clone());
        }
        paths
    }

    pub(super) fn paste_files(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(clipboard) = cx.read_from_clipboard() else {
            return false;
        };
        if clipboard.text().is_some_and(|text| !text.trim().is_empty()) {
            return false;
        }
        let (mut paths, mut names) = (Vec::new(), Vec::new());
        for entry in clipboard.into_entries() {
            match entry {
                ClipboardEntry::ExternalPaths(copied) => paths.extend_from_slice(copied.paths()),
                ClipboardEntry::Image(image) => {
                    let kind = image.format.extension();
                    let head = self.head.id;
                    let pasted = self.store.paste_image(self.place, head, kind, &image.bytes);
                    match pasted {
                        Ok(path) => {
                            names.extend(named(&path));
                            self.pasted.push(path);
                        }
                        Err(loss) => self.loss = Some(loss.to_string()),
                    }
                }
                ClipboardEntry::String(_) => {}
            }
        }
        let found = !paths.is_empty() || !names.is_empty();
        if !paths.is_empty() {
            self.bring(paths, window, cx);
        }
        if !names.is_empty() {
            self.cite(&names, window, cx);
        }
        found
    }

    pub(super) fn stow(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let sent = self.pasted.iter().filter(|path| cites(text, path));
        for path in sent.cloned().collect::<Vec<_>>() {
            match self.store.keep_image(self.place, self.head.id, &path) {
                Ok(kept) => {
                    self.pasted.retain(|item| *item != path);
                    self.take(vec![kept], cx);
                }
                Err(loss) => {
                    self.loss = Some(loss.to_string());
                    cx.notify();
                    return false;
                }
            }
        }
        self.sweep(cx);
        true
    }

    fn sweep(&mut self, cx: &App) {
        if self.pasted.is_empty() {
            return;
        }
        let answers = self.topics.iter().map(|topic| {
            let answer = self.answers.get(&topic.id);
            answer.map_or_else(
                || self.draft(Some(topic.id)),
                |answer| answer.input.read(cx).value().to_string(),
            )
        });
        let written = self.compose.read(cx).value().to_string();
        let drafts = answers.chain([written]).collect::<Vec<_>>();
        let store = self.store.clone();
        self.pasted.retain(|path| {
            drafts.iter().any(|text| cites(text, path)) || store.discard_image(path).is_err()
        });
    }

    pub(super) fn bring(
        &mut self,
        paths: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let names = paths.iter().filter_map(|path| named(path));
        let names = names.collect::<Vec<_>>();
        self.take(paths, cx);
        self.cite(&names, window, cx);
    }

    fn cite(&mut self, names: &[String], window: &mut Window, cx: &mut Context<Self>) {
        let text = format!("{} ", names.join(", "));
        let answers = self.answers.values().map(|answer| &answer.input);
        let writing = answers
            .into_iter()
            .find(|input| input.focus_handle(cx).is_focused(window))
            .cloned();
        match writing {
            Some(input) => input.update(cx, |input, cx| input.insert(text, window, cx)),
            None => self.insert(&text, window, cx),
        }
    }

    pub(super) fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.insert(&text, window, cx);
        }
    }

    pub fn insert(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown().filter(|_| !self.composing());
        let field = match shown.filter(|topic| self.session.began(*topic)) {
            Some(topic) => self.editor(topic, window, cx).input.clone(),
            None => {
                self.composing = true;
                self.compose.clone()
            }
        };
        field.update(cx, |compose, cx| {
            compose.focus(window, cx);
            compose.insert(text.to_owned(), window, cx);
        });
    }

    pub(super) fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.session.held() {
            return self.withdraw(index, window, cx);
        }
        if self.started() && self.composing() {
            return self.compose(false, window, cx);
        }
        self.stop(cx);
    }

    pub fn branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if blank(&self.compose, cx) {
            self.compose(false, window, cx);
        }
        cx.emit(Noted::Branch(self.topic_now(), String::new()));
    }

    pub(super) fn stop(&mut self, cx: &mut Context<Self>) {
        match self.session.state() {
            State::Idle => return,
            State::Paused => {
                self.session.halt();
                self.keep(cx);
            }
            _ => self.interrupt(),
        }
        cx.notify();
    }

    pub(super) fn pause(&mut self, cx: &mut Context<Self>) {
        if self.session.pause() {
            self.interrupt();
        }
        cx.notify();
    }

    pub(super) fn proceed(&mut self, cx: &mut Context<Self>) {
        let ready = self.session.proceed();
        self.deliver(ready, cx);
        cx.notify();
    }

    fn interrupt(&mut self) {
        if let Some(Err(fault)) = self.talk.as_mut().map(|talk| talk.stop()) {
            self.session.fail(fault.to_string());
        }
    }

    fn covered(&self, ask: &Ask) -> bool {
        matches!(ask.step, Step::Read(_)) && self.attached.covers(Path::new(&ask.detail))
    }

    fn reply(&mut self, ask: &str, allow: bool) -> bool {
        match self.talk.as_mut().map(|talk| talk.answer(ask, allow)) {
            Some(Err(fault)) => {
                self.session.fail(fault.to_string());
                false
            }
            _ => true,
        }
    }

    pub(super) fn attend(&mut self, errand: &str, ask: &str, allow: bool, cx: &mut Context<Self>) {
        if self.reply(ask, allow) {
            self.session.attended(errand, ask);
        }
        cx.emit(Noted::Changed);
        cx.notify();
    }

    pub(super) fn end(&mut self, errand: &str, cx: &mut Context<Self>) {
        if let Some(Err(fault)) = self.talk.as_mut().map(|talk| talk.end(errand)) {
            self.session.fail(fault.to_string());
        }
        cx.notify();
    }

    pub(super) fn answer(&mut self, ask: &str, allow: bool, cx: &mut Context<Self>) {
        if allow && matches!(self.session.state(), State::Waiting(ask) if ask.step == Step::Plan) {
            self.tuning.mode = Mode::Ask;
            self.head.tuning = Some(self.tuning.clone());
            if let Some(opened) = &mut self.opened {
                opened.tuning.mode = Mode::Ask;
            }
        }
        if self.reply(ask, allow) {
            self.session.answered();
        }
        self.mirror(cx);
        cx.notify();
    }

    pub(super) fn retake(&mut self, topic: Uuid, cx: &mut Context<Self>) {
        let ready = self.session.retake(topic);
        self.rise();
        self.send(ready, cx);
        cx.notify();
    }

    pub(super) fn dismiss(&mut self, topic: Uuid, cx: &mut Context<Self>) {
        self.session.dismiss(topic);
        self.keep(cx);
        cx.notify();
    }

    pub(super) fn resume(&mut self, topic: Uuid, cx: &mut Context<Self>) {
        let ready = self.session.resume(topic);
        self.rise();
        self.send(ready, cx);
        cx.notify();
    }

    pub fn fit(&mut self, room: Size<Pixels>, cx: &mut Context<Self>) {
        self.room = room;
        let zoom = theme::zoom(cx);
        if std::mem::replace(&mut self.zoom, zoom) != zoom {
            self.scroll.remeasure();
        }
        let least = if self.session.turns().is_empty() {
            BLANK_ROWS
        } else {
            ROWS
        };
        let most = ((room.height / 2. / theme::pixels(ROW, cx)) as usize).max(least);
        if self.rows != (least, most) {
            self.rows = (least, most);
            self.compose
                .update(cx, |compose, cx| compose.set_auto_grow(least, most, cx));
        }
    }

    pub fn reveal(&mut self, cx: &mut Context<Self>) {
        if self.pick(None) {
            self.revealing = true;
            return cx.notify();
        }
        self.trail.glide = None;
        self.scroll.scroll_to(ListOffset {
            item_ix: REST,
            offset_in_item: px(0.),
        });
        self.scroll
            .scroll_by(-self.scroll.viewport_bounds().size.height);
        cx.notify();
    }

    pub(super) fn follow(&mut self, bottom: Pixels, cx: &mut Context<Self>) -> bool {
        let hidden = bottom + BREATH - self.scroll.viewport_bounds().bottom();
        if hidden > px(1.) {
            self.scroll.scroll_by(hidden);
            cx.notify();
        }
        hidden > px(1.)
    }

    fn land(&mut self) {
        self.rise();
        self.landing = true;
        let newest = self.topics.first().map(|topic| topic.id);
        self.trail.rest(self.shown() == newest);
    }

    fn rise(&self) {
        self.scroll.scroll_to(ListOffset::default());
    }

    fn arrange(&mut self) {
        let shown = self.shown();
        self.topics = topics(self.session.turns());
        if !self.started() {
            return;
        }
        if self.scroll.item_count() == NEWEST {
            self.scroll.splice(NEWEST..NEWEST, 2);
        }
        if self.moving {
            self.chosen = None;
        } else if self.shown() != shown {
            self.chosen = shown;
        }
        if self.shown() != shown {
            self.scroll.splice(NEWEST..NEWEST + 1, 1);
        }
    }
}

#[cfg(test)]
impl Sheet {
    pub fn written(&self, cx: &App) -> String {
        self.compose.read(cx).value().to_string()
    }

    pub fn resting(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    pub fn texts(&self) -> Vec<String> {
        self.session
            .turns()
            .iter()
            .map(|turn| turn.text.clone())
            .collect()
    }
}

fn named(path: &Path) -> Option<String> {
    let name = path.file_name()?;
    Some(name.to_string_lossy().into_owned())
}

fn cites(text: &str, path: &Path) -> bool {
    named(path).is_some_and(|name| text.contains(&name))
}
