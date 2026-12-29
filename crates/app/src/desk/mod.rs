mod apart;
mod board;
mod branch;
mod caller;
mod closing;
mod context;
mod flag;
mod fleet;
mod fork;
mod form;
mod import;
mod menu;
mod page;
mod panel;
mod persona;
mod picker;
mod post;
mod requests;
mod scope;
mod sidebar;
mod spot;
#[cfg(test)]
mod tests;
mod update;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use about_core::attached::add;
use about_core::session::{Errand, State};
use about_core::store::Place;
use about_infra::os::Flag;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{
    Icon, Sizable as _, TITLE_BAR_HEIGHT, TitleBar, window_corner_radii, window_paddings,
};
use gpui_kit::prelude::*;
use gpui_kit::*;
use uuid::Uuid;

use crate::library::Library;
use crate::session::{Desktop, Noted, Sheet};
use crate::shell;
use crate::theme;
use crate::ui::{self, Glyph, Key, Viewer, ago, viewer};
use fork::glyph;

use fleet::{Deck, Fleet};
use page::Page;
use panel::Panel;
use scope::Scope;
use spot::Spot;

const CONTEXT: &str = "Desk";
const BAR: f32 = 34.;
const SIDEBAR: Pixels = px(296.);
const NOTCH: i16 = 10;
const NARROW: Pixels = px(860.);
const REST: Duration = Duration::from_millis(500);
const UNTITLED: &str = "Sem título";
const SESSION: [Key; 2] = [Key::Ctrl, Key::Letter("N")];
const THREAD: [Key; 3] = [Key::Ctrl, Key::Shift, Key::Letter("N")];
const FOLD: [Key; 2] = [Key::Ctrl, Key::Letter("B")];
pub const NEW: &str = "Sessão nova";
pub const BRANCH: &str = "Subsessão nova";

actions!(
    desk,
    [
        NewSession,
        NewThread,
        NewTopic,
        ToggleSidebar,
        Grow,
        Shrink,
        Quit
    ]
);

pub fn bind(cx: &mut App) {
    viewer::bind(cx);
    cx.bind_keys([
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("ctrl-n", NewSession, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-n", NewThread, Some(CONTEXT)),
        KeyBinding::new("ctrl-alt-n", NewTopic, Some(CONTEXT)),
        KeyBinding::new("ctrl-b", ToggleSidebar, Some(CONTEXT)),
        KeyBinding::new("ctrl-+", Grow, Some(CONTEXT)),
        KeyBinding::new("ctrl-_", Shrink, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-add", Grow, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-subtract", Shrink, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sign {
    Quiet,
    Paused,
    Working,
    Yours,
}

struct Naming {
    spot: Spot,
    input: Entity<InputState>,
    _done: Subscription,
}

pub struct Desk {
    desktop: Desktop,
    library: Library,
    fleet: Entity<Fleet>,
    scope: Scope,
    title: String,
    folded: HashSet<Uuid>,
    naming: Option<Naming>,
    page: Option<(Page, Subscription)>,
    panel: Option<Panel>,
    viewer: Option<(Entity<Viewer>, Subscription)>,
    stood: HashMap<Uuid, Spot>,
    flag: Flag,
    at: Spot,
    sidebar: bool,
    room: Size<Pixels>,
    moving: Option<Task<()>>,
    focus: FocusHandle,
}

impl Desk {
    pub fn new(
        desktop: Desktop,
        folder: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        theme::dress(desktop.store.tone(), cx);
        if let Some(glass) = desktop.store.glass() {
            theme::glaze(glass, cx);
        }
        if let Some(zoom) = desktop.store.zoom() {
            theme::resize(zoom, cx);
        }
        let mut library = Library::open(desktop.store.clone(), None);
        let thread = match folder {
            Some(folder) => Some(library.thread_at(folder)),
            None => library.recent(),
        };
        let fleet = cx.new(|_| Fleet::default());
        Self::quits(&fleet, cx);
        let at = thread.map_or(Spot::Nowhere, Spot::Thread);
        let mut desk = Self::build(desktop, fleet, library, Scope::Whole, at, window, cx);
        if let Some(thread) = thread.filter(|thread| desk.bare(*thread)) {
            desk.begin(thread, None, window, cx);
        }
        desk
    }

    fn bare(&self, thread: Uuid) -> bool {
        let shelf = self.library.shelf(thread);
        shelf.is_some_and(|shelf| shelf.heads.is_empty())
    }

    fn build(
        desktop: Desktop,
        fleet: Entity<Fleet>,
        library: Library,
        scope: Scope,
        at: Spot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let others = library.shelves.iter().map(|shelf| shelf.thread.id);
        let folded = others.filter(|id| *id != at.thread()).collect();
        let deck = Deck {
            desk: cx.weak_entity(),
            window: window.window_handle(),
            scope,
            shown: None,
        };
        let me = cx.entity_id();
        fleet.update(cx, |fleet, _| fleet.enlist(me, deck));
        Self::guard(&fleet, window, cx);
        cx.observe_in(&fleet, window, |desk, _, window, cx| {
            desk.fly(false, window, cx);
            cx.notify();
        })
        .detach();
        cx.observe_window_activation(window, Self::turned).detach();
        if scope == Scope::Whole {
            cx.observe_window_bounds(window, Self::moved).detach();
            Self::attune(window, cx);
        }
        cx.subscribe_in(&fleet, window, Self::heard).detach();
        cx.observe_self(Self::spread).detach();
        cx.observe_window_appearance(window, |_, _, cx| theme::dress(theme::tone(cx), cx))
            .detach();
        cx.on_release(move |desk, cx| desk.moor(me, cx)).detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            desktop,
            library,
            fleet,
            scope,
            title: String::new(),
            folded,
            naming: None,
            page: None,
            panel: None,
            viewer: None,
            stood: HashMap::new(),
            flag: Flag::default(),
            at,
            sidebar: true,
            room: Size::default(),
            moving: None,
            focus,
        }
    }

    fn moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.moving = Some(cx.spawn_in(window, async move |desk, cx| {
            cx.background_executor().timer(REST).await;
            let saved = desk.update_in(cx, |desk, window, cx| {
                desk.library.save_frame(&shell::frame(window, cx));
            });
            saved.ok();
        }));
    }

    fn go(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let root = self.parent(spot).unwrap_or(spot);
        if !self.scope.holds(root) {
            window.remove_window();
            return;
        }
        let shown = match root {
            Spot::Session(_, session) => Some(session),
            _ => None,
        };
        let me = cx.entity_id();
        let other = shown.and_then(|session| self.fleet.read(cx).showing(session, me));
        if let Some(deck) = other.clone() {
            Self::send(deck, Some(spot), cx);
        }
        let shown = shown.filter(|_| other.is_none());
        self.page = None;
        self.panel = None;
        self.leave(Some(spot), cx);
        self.at = spot;
        self.folded.remove(&spot.thread());
        self.fleet.update(cx, |fleet, _| fleet.show(me, shown));
        if other.is_some() {
            self.focus.focus(window, cx);
            cx.notify();
            return;
        }
        if let Some(session) = shown {
            self.claim(root.thread(), session, window, cx);
        }
        match spot {
            Spot::Session(thread, session) => {
                self.fleet
                    .update(cx, |fleet, cx| fleet.mark(session, true, cx));
                if let Some(sheet) = self.claim(thread, session, window, cx) {
                    Sheet::refocus(&sheet, window, cx);
                }
            }
            _ => self.focus.focus(window, cx),
        }
        cx.notify();
    }

    fn known(&self, session: Uuid, cx: &App) -> Option<Entity<Sheet>> {
        self.fleet.read(cx).sheet(session)
    }

    fn away(&self, session: Uuid, cx: &Context<Self>) -> bool {
        let fleet = self.fleet.read(cx);
        fleet.sheet(session).is_some() && !fleet.owns(cx.entity_id(), session)
    }

    fn forget(&self, session: Uuid, cx: &mut Context<Self>) {
        self.fleet
            .update(cx, |fleet, cx| fleet.drop_sheet(session, cx));
    }

    fn leave(&mut self, next: Option<Spot>, cx: &mut Context<Self>) {
        let Spot::Session(thread, session) = self.at else {
            return;
        };
        let own = self.known(session, cx).filter(|_| !self.away(session, cx));
        let Some(sheet) = own else {
            return;
        };
        if !sheet.read(cx).blank(cx) {
            sheet.update(cx, |sheet, cx| sheet.save_draft(cx));
            self.library.note(thread, sheet.read(cx).head());
        } else if next != Some(self.at) {
            self.forget(session, cx);
            self.library.drop_session(thread, session);
        }
    }

    fn sheet(
        &mut self,
        thread: Uuid,
        session: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<Sheet>> {
        if let Some(sheet) = self.known(session, cx) {
            return Some(sheet);
        }
        let head = self.library.head(thread, session)?.clone();
        let shelf = self.library.shelf(thread)?;
        let sheet = cx.new(|cx| {
            Sheet::new(
                &self.desktop,
                &self.library.profile,
                &shelf.thread,
                head,
                window,
                cx,
            )
        });
        self.berth(&sheet, window, cx);
        Some(sheet)
    }

    fn claim(
        &mut self,
        thread: Uuid,
        session: Uuid,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Entity<Sheet>> {
        let sheet = self.sheet(thread, session, window, cx)?;
        if !self.fleet.read(cx).owns(cx.entity_id(), session) {
            self.adopt(&sheet, window, cx);
        }
        Some(sheet)
    }

    fn adopt(&mut self, sheet: &Entity<Sheet>, window: &mut Window, cx: &mut Context<Self>) {
        sheet.update(cx, |sheet, cx| sheet.rehome(window, cx));
        self.berth(sheet, window, cx);
    }

    fn berth(&mut self, sheet: &Entity<Sheet>, window: &mut Window, cx: &mut Context<Self>) {
        let (thread, session) = (sheet.read(cx).place().thread, sheet.read(cx).head().id);
        let heard = cx.subscribe_in(sheet, window, move |desk, sheet, event, window, cx| {
            match event {
                Noted::Call(call) => return desk.call(sheet, call, cx),
                Noted::Judged(context, verdict) => {
                    let place = sheet.read(cx).place();
                    desk.judge(place, *context, verdict, cx);
                }
                Noted::Look(images, index) => {
                    return desk.look(images.clone(), *index, window, cx);
                }
                Noted::Detach(path) => return desk.detach(thread, path, cx),
                Noted::Branch(topic, passage) => {
                    return desk.open_branch(sheet, *topic, passage, window, cx);
                }
                Noted::Migrate => return desk.migrate(sheet, window, cx),
                Noted::Fork(index) => return desk.fork(sheet, *index, window, cx),
                Noted::Trunk => {
                    if let Some(trunk) = desk.trunk(Spot::Session(thread, session)) {
                        desk.go(trunk, window, cx);
                    }
                    return;
                }
                _ => {}
            }
            desk.library.note(thread, sheet.read(cx).head());
            let spot = Spot::Session(thread, session);
            let seen = desk.at == spot || desk.parent(desk.at) == Some(spot);
            if matches!(event, Noted::Ended) {
                let active = window.is_window_active();
                desk.fleet.update(cx, |fleet, cx| match seen {
                    false => fleet.mark(session, false, cx),
                    true if !active => fleet.miss(session, cx),
                    true => {}
                });
            }
            let sign = desk.sign(session, cx);
            let asks = sheet.read(cx).requests().into_iter();
            let asks = asks.map(|request| request.ask.id).collect();
            desk.fleet
                .update(cx, |fleet, cx| fleet.signal(session, sign, asks, cx));
            cx.notify();
        });
        let me = cx.entity_id();
        self.fleet.update(cx, |fleet, _| {
            fleet.berth(session, sheet.clone(), me, heard);
        });
    }

    fn begin(
        &mut self,
        thread: Uuid,
        folder: Option<Uuid>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(session) = self.library.add_session(thread, folder) {
            if let Some(folder) = folder {
                self.folded.remove(&folder);
            }
            self.go(Spot::Session(thread, session), window, cx);
        }
    }

    fn begin_thread(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let thread = self.library.add_thread(UNTITLED);
        self.begin(thread, None, window, cx);
        self.name(Spot::Thread(thread), window, cx);
    }

    fn nowhere(&self, cx: &mut Context<Self>) -> Div {
        let button = Button::new("first-thread")
            .primary()
            .label("Nova thread")
            .on_click(cx.listener(|desk, _, window, cx| desk.begin_thread(window, cx)));
        let body = div()
            .flex()
            .flex_col()
            .items_center()
            .gap_4()
            .text_size(theme::size(15.))
            .text_color(rgb(theme::palette().faded))
            .child("Nenhuma thread neste perfil.")
            .child(ui::keyed(button, &THREAD));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(ui::enter("nowhere", point(px(0.), px(8.)), body))
    }

    fn begin_folder(&mut self, thread: Uuid, window: &mut Window, cx: &mut Context<Self>) {
        let folder = self
            .library
            .edit(thread, |thread| thread.fold("Nova pasta"));
        if let Some(folder) = folder {
            self.folded.remove(&thread);
            self.sidebar = true;
            self.name(Spot::Folder(thread, folder), window, cx);
        }
    }

    fn begin_topic(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.at.id();
        if self.page.is_some() || self.away(session, cx) {
            return;
        }
        if let Some(sheet) = self
            .known(session, cx)
            .filter(|sheet| sheet.read(cx).grows())
        {
            sheet.update(cx, |sheet, cx| sheet.visit(None, window, cx));
        }
    }

    fn label(&self, spot: Spot) -> String {
        let shelf = self.library.shelf(spot.thread());
        let name = match spot {
            Spot::Nowhere => None,
            Spot::Thread(_) => shelf.map(|shelf| shelf.thread.name.clone()),
            Spot::Folder(_, id) => shelf.and_then(|shelf| {
                let mut folders = shelf.thread.folders.iter();
                folders
                    .find(|folder| folder.id == id)
                    .map(|folder| folder.name.clone())
            }),
            Spot::Session(thread, id) => {
                let head = self.library.head(thread, id);
                let blank = match head.is_some_and(|head| head.origin.is_some()) {
                    true => BRANCH,
                    false => NEW,
                };
                let title = head.map(|head| head.title.clone());
                title
                    .filter(|title| !title.is_empty())
                    .or(Some(blank.into()))
            }
        };
        name.unwrap_or_default()
    }

    fn name(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let label = self.label(spot);
        let input = cx.new(|cx| InputState::new(window, cx).default_value(label));
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        let done = cx.subscribe_in(&input, window, |desk, _, event, window, cx| match event {
            InputEvent::PressEnter { .. } => desk.named(true, window, cx),
            InputEvent::Blur if window.is_window_active() => desk.named(false, window, cx),
            _ => {}
        });
        self.naming = Some(Naming {
            spot,
            input,
            _done: done,
        });
        cx.notify();
    }

    fn named(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(naming) = self.naming.take() else {
            return;
        };
        let name = naming.input.read(cx).value().trim().to_owned();
        if !name.is_empty() {
            match naming.spot {
                Spot::Nowhere => {}
                Spot::Thread(thread) => {
                    self.library.edit(thread, |thread| thread.name = name);
                }
                Spot::Folder(thread, id) => {
                    self.library.edit(thread, |thread| {
                        if let Some(folder) = thread.folder(id) {
                            folder.name = name;
                        }
                    });
                }
                Spot::Session(thread, id) => {
                    self.library.revise(thread, id, |head| head.title = name);
                    self.revised(thread, id, cx);
                }
            }
        }
        if back || window.focused(cx).is_none() {
            self.return_focus(window, cx);
        }
        cx.notify();
    }

    fn unname(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.naming = None;
        self.return_focus(window, cx);
        cx.notify();
    }

    fn return_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.at {
            Spot::Session(_, id) if self.known(id, cx).is_some() => {
                if let Some(sheet) = self.known(id, cx) {
                    Sheet::refocus(&sheet, window, cx);
                }
            }
            _ => self.focus.focus(window, cx),
        }
    }

    fn revised(&mut self, thread: Uuid, session: Uuid, cx: &mut Context<Self>) {
        if let (Some(sheet), Some(head)) = (
            self.known(session, cx),
            self.library.head(thread, session).cloned(),
        ) {
            sheet.update(cx, |sheet, _| sheet.revise(&head));
        }
    }

    fn shift(&mut self, session: Spot, folder: Option<Uuid>, cx: &mut Context<Self>) {
        let (thread, id) = (session.thread(), session.id());
        self.library.revise(thread, id, |head| head.folder = folder);
        self.revised(thread, id, cx);
        cx.notify();
    }

    fn discard(&mut self, spot: Spot, window: &mut Window, cx: &mut Context<Self>) {
        let thread = spot.thread();
        let parent = self.parent(self.at);
        match spot {
            Spot::Nowhere => {}
            Spot::Thread(_) => {
                let heads = self.library.shelf(thread).map(|shelf| &shelf.heads);
                for head in heads.into_iter().flatten() {
                    self.forget(head.id, cx);
                }
                self.library.drop_thread(thread);
            }
            Spot::Folder(_, id) => {
                self.library.edit(thread, |thread| {
                    thread.folders.retain(|folder| folder.id != id)
                });
            }
            Spot::Session(_, id) => {
                let shelf = self.library.shelf(thread);
                let branches = shelf.into_iter().flat_map(|shelf| shelf.branches(id));
                let gone = branches.map(|head| head.id).chain([id]);
                for id in gone.collect::<Vec<_>>() {
                    self.forget(id, cx);
                    self.library.drop_session(thread, id);
                }
            }
        }
        if self.at == spot
            || parent == Some(spot)
            || (matches!(spot, Spot::Thread(_)) && self.at.thread() == thread)
        {
            match (spot, self.library.recent()) {
                (Spot::Session(..), _) => {
                    let back = parent.filter(|parent| *parent != spot);
                    self.go(back.unwrap_or(Spot::Thread(thread)), window, cx)
                }
                (_, Some(thread)) => self.go(Spot::Thread(thread), window, cx),
                (_, None) => self.go(Spot::Nowhere, window, cx),
            }
        }
        cx.notify();
    }

    fn attach(&mut self, thread: Uuid, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.library.edit(thread, |thread| {
            paths
                .into_iter()
                .for_each(|path| add(&mut thread.attached, path))
        });
        self.settle(thread, cx);
    }

    pub fn look(
        &mut self,
        images: Vec<PathBuf>,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let viewer = cx.new(|cx| Viewer::new(images, index, window, cx));
        let closed = cx.subscribe_in(&viewer, window, |desk, _, _: &DismissEvent, window, cx| {
            desk.viewer = None;
            desk.return_focus(window, cx);
            cx.notify();
        });
        self.viewer = Some((viewer, closed));
        cx.notify();
    }

    fn detach(&mut self, thread: Uuid, path: &Path, cx: &mut Context<Self>) {
        self.library
            .edit(thread, |thread| thread.attached.retain(|item| item != path));
        self.settle(thread, cx);
    }

    fn settle(&mut self, thread: Uuid, cx: &mut Context<Self>) {
        if let Some(shelf) = self.library.shelf(thread) {
            for head in &shelf.heads {
                if let Some(sheet) = self.known(head.id, cx) {
                    sheet.update(cx, |sheet, _| sheet.settle(&shelf.thread));
                }
            }
        }
        cx.notify();
    }

    fn peers(&self, place: Place, session: Uuid, cx: &App) -> String {
        let heads = self.library.store.sessions(place).unwrap_or_default();
        let lines = heads
            .iter()
            .filter(|head| head.id != session && head.origin.is_none())
            .map(|head| {
                let state = match self.sign(head.id, cx) {
                    Sign::Quiet => "parada",
                    Sign::Paused => "pausada",
                    Sign::Working => "trabalhando agora",
                    Sign::Yours => "esperando o usuário",
                };
                let title = if head.title.is_empty() {
                    NEW
                } else {
                    &head.title
                };
                let last = head
                    .excerpt
                    .as_ref()
                    .map(|(_, text)| text.replace('\n', " "));
                format!(
                    "- {title} ({state}, {}): {}",
                    ago(head.updated),
                    last.unwrap_or_default()
                )
            })
            .collect::<Vec<_>>();
        if lines.is_empty() {
            "Esta é a única sessão da thread.".to_owned()
        } else {
            lines.join("\n")
        }
    }

    fn sign(&self, session: Uuid, cx: &App) -> Sign {
        let sheet = self.known(session, cx);
        let sheet = sheet.as_ref().map(|sheet| sheet.read(cx));
        let state = sheet.map(|sheet| sheet.state().clone());
        let errands = sheet.map_or(&[][..], |sheet| sheet.errands());
        match state {
            Some(State::Waiting(_)) => Sign::Yours,
            _ if errands.iter().any(|errand| !errand.asks.is_empty()) => Sign::Yours,
            Some(State::Working(_)) => Sign::Working,
            _ if errands.iter().any(Errand::running) => Sign::Working,
            Some(State::Paused) => Sign::Paused,
            _ if self.fleet.read(cx).unseen(session) => Sign::Yours,
            _ => Sign::Quiet,
        }
    }

    fn signs(&self, sessions: impl Iterator<Item = Uuid>, cx: &App) -> Sign {
        let all = sessions.map(|id| self.sign(id, cx)).collect::<Vec<_>>();
        [Sign::Yours, Sign::Working, Sign::Paused]
            .into_iter()
            .find(|sign| all.contains(sign))
            .unwrap_or(Sign::Quiet)
    }

    fn fold(&mut self, cx: &mut Context<Self>) {
        self.sidebar = !self.sidebar;
        cx.notify();
    }

    fn zoom(&mut self, notch: i16, cx: &mut Context<Self>) {
        let before = theme::zoom(cx);
        theme::resize(before.saturating_add_signed(notch), cx);
        let now = theme::zoom(cx);
        if now != before {
            self.library.save_zoom(now);
        }
    }

    fn folder(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let color = match self.sidebar || self.requests(cx).is_empty() {
            true => theme::palette().faded,
            false => theme::palette().pencil,
        };
        let tip = if self.sidebar {
            "Esconder a lateral"
        } else {
            "Mostrar a lateral"
        };
        div()
            .id("fold")
            .flex_none()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .tooltip(ui::hint(tip, &FOLD))
            .child(
                Button::new("fold-sidebar")
                    .ghost()
                    .small()
                    .icon(Icon::from(Glyph::Sidebar).text_color(rgb(color)))
                    .accessibility_label(tip)
                    .on_click(cx.listener(|desk, _, _, cx| desk.fold(cx))),
            )
    }

    fn trail(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let thread = Spot::Thread(self.at.thread());
        let folder = match self.parent(self.at).unwrap_or(self.at) {
            Spot::Session(thread, id) => self
                .library
                .head(thread, id)
                .and_then(|head| head.folder)
                .map(|folder| self.label(Spot::Folder(thread, folder)))
                .filter(|name| !name.is_empty()),
            _ => None,
        };
        let part = |glyph: Glyph, text: String| {
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(Icon::from(glyph).size(theme::size(14.)))
                .child(text)
        };
        let split = || div().text_color(rgb(theme::palette().line)).child("/");
        div()
            .flex()
            .items_center()
            .gap_2()
            .overflow_hidden()
            .text_size(theme::size(13.))
            .text_color(rgb(theme::palette().faded))
            .map(|this| match &self.page {
                Some((page, _)) => this.child(page.title(cx)),
                None => this,
            })
            .when(
                self.page.is_none() && self.scope.wide() && self.at != Spot::Nowhere,
                |this| {
                    this.child(
                        part(Glyph::Thread, self.label(thread))
                            .id("trail")
                            .cursor_pointer()
                            .hover(|style| style.text_color(rgb(theme::palette().pencil)))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(
                                cx.listener(move |desk, _, window, cx| desk.go(thread, window, cx)),
                            ),
                    )
                    .when_some(folder, |this, name| {
                        this.child(split()).child(part(Glyph::Folder, name))
                    })
                },
            )
            .when(self.page.is_none(), |this| {
                this.when_some(self.parent(self.at), |this, parent| {
                    this.when(self.scope.wide(), |this| this.child(split()))
                        .child(
                            part(Glyph::Session, self.label(parent))
                                .id("trail-parent")
                                .cursor_pointer()
                                .hover(|style| style.text_color(rgb(theme::palette().pencil)))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(cx.listener(move |desk, _, window, cx| {
                                    desk.go(parent, window, cx)
                                })),
                        )
                })
                .when(matches!(self.at, Spot::Session(..)), |this| {
                    let head = self.library.head(self.at.thread(), self.at.id());
                    let glyph = head.map_or(Glyph::Session, glyph);
                    let first = !self.scope.wide() && self.parent(self.at).is_none();
                    this.when(!first, |this| this.child(split())).child(
                        part(glyph, self.label(self.at)).text_color(rgb(theme::palette().graphite)),
                    )
                })
            })
    }
}

impl Render for Desk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match self.scope {
            Scope::Whole => "about".to_owned(),
            _ => self.label(self.parent(self.at).unwrap_or(self.at)),
        };
        if self.title != title {
            window.set_window_title(&title);
            self.title = title;
        }
        let bar = theme::pixels(BAR, cx).max(TITLE_BAR_HEIGHT);
        let view = window.viewport_size();
        let frame = window_paddings(window);
        let width = view.width - frame.left - frame.right;
        let sidebar = self.sidebar && width >= NARROW;
        self.room = size(
            width - if sidebar { SIDEBAR } else { px(0.) },
            view.height - frame.top - frame.bottom - bar,
        );
        let corners = window_corner_radii(window, cx);
        let page = self.page.as_ref().map(|(page, _)| page.body());
        let content = match self.at {
            _ if page.is_some() => page,
            spot if self.away(self.parent(spot).unwrap_or(spot).id(), cx) => {
                Some(self.elsewhere(cx).into_any_element())
            }
            spot if self.parent(spot).is_some() => {
                let parent = self.parent(spot);
                parent.and_then(|parent| {
                    let both = self.beside(parent, window, cx)?;
                    Some(both.into_any_element())
                })
            }
            Spot::Session(thread, session) => {
                let room = self.room;
                self.sheet(thread, session, window, cx).map(|sheet| {
                    self.root(&sheet, cx);
                    sheet.update(cx, |sheet, cx| sheet.fit(room, cx));
                    sheet.into_any_element()
                })
            }
            Spot::Nowhere => Some(self.nowhere(cx).into_any_element()),
            spot => Some(
                self.board(spot.thread(), corners.bottom_right, cx)
                    .into_any_element(),
            ),
        };
        let viewer = self.viewer.as_ref().map(|(viewer, _)| viewer.clone());
        let fleet = self.fleet.clone();
        let closer = move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            if Self::closes(&fleet, window, cx) {
                window.remove_window();
            }
        };
        let loss = self.library.loss.clone();
        div()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|desk, _: &NewSession, window, cx| {
                if desk.at == Spot::Nowhere {
                    desk.begin_thread(window, cx)
                } else if !matches!(desk.scope, Scope::Session(..)) {
                    desk.begin(desk.at.thread(), None, window, cx)
                }
            }))
            .on_action(cx.listener(|desk, _: &NewThread, window, cx| {
                if desk.scope == Scope::Whole {
                    desk.begin_thread(window, cx)
                }
            }))
            .on_action(cx.listener(|desk, _: &NewTopic, window, cx| desk.begin_topic(window, cx)))
            .on_action(cx.listener(|desk, _: &ToggleSidebar, _, cx| {
                desk.fold(cx);
            }))
            .on_action(cx.listener(|desk, _: &Grow, _, cx| desk.zoom(NOTCH, cx)))
            .on_action(cx.listener(|desk, _: &Shrink, _, cx| desk.zoom(-NOTCH, cx)))
            .relative()
            .flex()
            .size_full()
            .text_color(rgb(theme::palette().ink))
            .font(theme::font(theme::USER, FontWeight::NORMAL))
            .when(sidebar, |this| {
                let body = div().h_full().child(self.sidebar(corners, cx));
                this.child(ui::enter(
                    "sidebar-in",
                    point(px(-24.), px(0.)),
                    body.flex_none(),
                ))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .bg(rgb(theme::palette().paper))
                    .rounded_r(corners.top_right)
                    .when(!sidebar, |this| this.rounded_l(corners.top_left))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .child(
                                div().flex_1().min_w_0().child(
                                    TitleBar::new()
                                        .h(bar)
                                        .window_controls(!cfg!(windows))
                                        .on_close_window(closer)
                                        .child(
                                            div()
                                                .flex()
                                                .flex_1()
                                                .min_w_0()
                                                .items_center()
                                                .justify_between()
                                                .gap_3()
                                                .pr_2()
                                                .when(width >= NARROW, |this| {
                                                    this.child(self.folder(cx))
                                                })
                                                .child(
                                                    div().flex_1().min_w_0().child(self.trail(cx)),
                                                )
                                                .children(self.brancher(cx)),
                                        ),
                                ),
                            )
                            .when(cfg!(windows), |this| this.child(ui::controls(bar, window))),
                    )
                    .children(loss.map(|loss| {
                        div()
                            .px_4()
                            .py_2()
                            .bg(rgb(theme::palette().work_soft))
                            .text_size(theme::size(13.))
                            .child(loss)
                    }))
                    .child(div().flex_1().min_h_0().children(content)),
            )
            .children(viewer.map(|viewer| {
                let veil = div().size_full().child(viewer);
                div()
                    .absolute()
                    .inset_0()
                    .rounded(corners.top_left)
                    .overflow_hidden()
                    .child(ui::enter("viewer-in", Point::default(), veil))
            }))
    }
}
