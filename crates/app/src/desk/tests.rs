use std::cell::RefCell;
use std::env::temp_dir;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use about_core::agent::{
    Agent, Ask, Brief, Call, Crew, Effort, End, Engine, Event, Face, Fault, Kind, Mode, News,
    Offer, Sink, Skin, Start, Step, Talk, Tool, Tuning,
};
use about_core::archive::{Archive, Past};
use about_core::context::Context as Note;
use about_core::frame::{Area, Frame};
use about_core::post::{Echo, Post, Target};
use about_core::profile::Profile;
use about_core::session::{Link, Turn, Voice};
use about_core::store::{Kept, Loss, Place, Store as _};
use about_core::tone::Tone;
use about_core::update::{Asset, Marks, Notes, Release, Slip, Supply, Version, Way};
use about_infra::disk::{Disk, Visit};
use about_infra::os::{Bar, Flag, Seal};
use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Bounds, ClipboardItem, Context, ElementId, Entity, Image, ImageFormat,
    KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, WindowBounds, point, px, size,
};
use uuid::Uuid;

use super::form::Verdict;
use super::page::Page;
use super::scope::Scope;
use super::spot::Spot;
use super::{Desk, bind};
use crate::session::{self, Desktop, Sheet};
use crate::shell;
use crate::theme;
use crate::upkeep::{State, Upkeep};

#[derive(Default)]
struct Log {
    sent: Vec<String>,
    briefs: Vec<Brief>,
    stops: usize,
    told: Vec<String>,
    ended: Vec<String>,
    answers: Vec<(String, bool)>,
    sink: Option<Sink>,
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Log>>, &'static str);

struct Drawer;

impl Archive for Drawer {
    fn list(&self) -> Vec<Past> {
        let past = |id: &str, title: &str, folder: &str, at| Past {
            link: Link {
                agent: "fake".into(),
                id: id.into(),
            },
            title: title.into(),
            folder: Some(folder.into()),
            at,
        };
        vec![
            past("grao", "Escolha do grão", "/srv/cafe", 10),
            past("agua", "Água do filtro", "/srv/cafe/agua", 20),
            past("cha", "Chá gelado", "/srv/cha", 30),
            past("sumida", "Sumida", "/srv/cha", 5),
        ]
    }

    fn read(&self, id: &str) -> Kept<Vec<Turn>> {
        if id == "sumida" {
            return Err(Loss {
                path: id.into(),
                why: "sumiu".into(),
            });
        }
        let topic = Uuid::now_v7();
        let turn = |voice, text: &str| Turn::new(topic, voice, format!("{text} {id}"));
        Ok(vec![
            turn(Voice::User, "pergunta"),
            turn(Voice::Agent, "resposta"),
        ])
    }
}

impl Agent for Fake {
    fn archive(&self) -> Option<Arc<dyn Archive>> {
        (self.1 == "fake").then(|| Arc::new(Drawer) as Arc<dyn Archive>)
    }

    fn face(&self) -> Face {
        Face {
            id: self.1,
            name: "Fake",
            icon: b"",
            light: Skin { tint: 0, wash: 0 },
            dark: Skin { tint: 0, wash: 0 },
        }
    }

    fn offer(&self) -> Offer {
        Offer {
            models: vec!["one".into(), "two".into()],
            efforts: Vec::new(),
            modes: vec![Mode::Plan, Mode::Ask, Mode::Auto],
            rules: false,
            open: false,
        }
    }

    fn open(&self, brief: &Brief, sink: Sink) -> Result<Box<dyn Talk>, Fault> {
        self.0.borrow_mut().briefs.push(brief.clone());
        self.0.borrow_mut().sink = Some(sink);
        Ok(Box::new(self.clone()))
    }
}

impl Talk for Fake {
    fn send(&mut self, text: &str) -> Result<(), Fault> {
        self.0.borrow_mut().sent.push(text.to_owned());
        Ok(())
    }

    fn stop(&mut self) -> Result<(), Fault> {
        self.0.borrow_mut().stops += 1;
        Ok(())
    }

    fn end(&mut self, errand: &str) -> Result<(), Fault> {
        self.0.borrow_mut().ended.push(errand.to_owned());
        Ok(())
    }

    fn tell(&mut self, _: &str, text: &str) -> Result<(), Fault> {
        self.0.borrow_mut().told.push(text.to_owned());
        Ok(())
    }

    fn answer(&mut self, ask: &str, allow: bool) -> Result<(), Fault> {
        self.0.borrow_mut().answers.push((ask.to_owned(), allow));
        Ok(())
    }
}

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        Self(temp_dir().join(format!("about-desk-{}", Uuid::now_v7())))
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

struct Bench<'a> {
    fake: Fake,
    desk: Entity<Desk>,
    cx: &'a mut VisualTestContext,
}

impl Bench<'_> {
    fn fresh(&mut self) {
        let desk = self.desk.clone();
        self.cx.update(|window, cx| {
            let sheet = desk.read(cx).known(desk.read(cx).at.id(), cx).unwrap();
            sheet.update(cx, |sheet, cx| sheet.visit(None, window, cx));
        });
        self.cx.run_until_parked();
    }

    fn write(&mut self, text: &str) {
        let desk = self.desk.clone();
        let idle = self.cx.update(|window, cx| {
            let sheet = desk.read(cx).known(desk.read(cx).at.id(), cx);
            sheet.is_some_and(|sheet| sheet.read(cx).resting(window))
        });
        if idle {
            self.fresh();
        }
        self.cx.simulate_input(text);
        self.send();
    }

    fn send(&mut self) {
        self.cx.simulate_keystrokes("ctrl-enter");
        self.pass();
    }

    fn pass(&mut self) {
        self.cx.executor().advance_clock(Duration::from_secs(1));
        self.cx.run_until_parked();
    }

    fn say(&mut self, event: Event) {
        self.fake.0.borrow().sink.as_ref().unwrap()(event);
        self.cx.run_until_parked();
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.click(id, cx);
        });
        self.cx.run_until_parked();
    }

    fn pick(&mut self, topic: usize) {
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.hover("rail", cx);
        });
        self.cx.run_until_parked();
        self.click(("stop", topic));
        self.cx
            .simulate_mouse_move(point(px(900.), px(790.)), None, Modifiers::default());
    }

    fn top(&mut self, id: impl Into<ElementId>) -> Pixels {
        let id = id.into();
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(id).bounds().top()
        })
    }

    fn roll(&mut self, by: f32) {
        self.frames(2);
        self.cx.simulate_event(ScrollEvent {
            position: point(px(700.), px(400.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(by))),
            ..Default::default()
        });
        self.frames(2);
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.cx.update(|window, cx| window.render_frame(cx));
            self.cx.run_until_parked();
        }
    }

    fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        let id = id.into();
        self.cx.update(|window, cx| {
            window.render_frame(cx);
            window.try_find(id).is_some()
        })
    }

    fn sheet(&mut self, act: impl FnOnce(&mut Sheet, &mut Context<Sheet>)) {
        let sheet = self
            .desk
            .read_with(self.cx, |desk, cx| desk.known(desk.at.id(), cx).unwrap());
        sheet.update(self.cx, act);
        self.cx.run_until_parked();
    }

    fn turns(&mut self) -> Vec<String> {
        self.desk.read_with(self.cx, |desk, cx| {
            let sheet = desk.known(desk.at.id(), cx).unwrap();
            sheet.read(cx).texts()
        })
    }

    fn list(&mut self) -> Vec<(String, String, bool)> {
        self.desk.read_with(self.cx, |desk, cx| {
            let sheet = desk.known(desk.at.id(), cx).unwrap();
            let entries = sheet.read(cx).entries(cx).into_iter();
            let entries = entries.map(|entry| (entry.name, entry.fact, entry.held));
            entries.collect()
        })
    }

    fn draft(&mut self) -> String {
        self.desk.read_with(self.cx, |desk, cx| {
            let sheet = desk.known(desk.at.id(), cx).unwrap();
            sheet.read(cx).written(cx)
        })
    }

    fn at(&mut self) -> Spot {
        self.desk.read_with(self.cx, |desk, _| desk.at)
    }

    fn profile(&mut self) -> Uuid {
        self.desk
            .read_with(self.cx, |desk, _| desk.library.profile.id)
    }

    fn names(&mut self) -> Vec<String> {
        self.desk.read_with(self.cx, |desk, _| {
            let shelves = desk.library.shelves.iter();
            shelves.map(|shelf| shelf.thread.name.clone()).collect()
        })
    }

    fn sent(&self) -> Vec<String> {
        let fresh = "[about] Novo tópico na mesma sessão.\n\n";
        let sent = &self.fake.0.borrow().sent;
        sent.iter().map(|text| text.replace(fresh, "")).collect()
    }
}

fn open<'a>(room: &Room, cx: &'a mut TestAppContext) -> Bench<'a> {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
        bind(cx);
        session::bind(cx);
    });
    let fake = Fake(Rc::default(), "fake");
    let mut made = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let desktop = Desktop {
            crew: Crew::new(
                Rc::new(fake.clone()),
                vec![Rc::new(Fake(fake.0.clone(), "other"))],
            ),
            store: Rc::new(Disk::new(&room.0)),
            home: PathBuf::from("/"),
        };
        let desk = cx.new(|cx| Desk::new(desktop, None, window, cx));
        desk.update(cx, |desk, cx| {
            if desk.at == Spot::Nowhere {
                let thread = desk.library.add_thread(super::UNTITLED);
                desk.begin(thread, None, window, cx);
            }
        });
        made = Some(desk.clone());
        Root::new(desk, window, cx)
    });
    cx.simulate_resize(size(px(1300.), px(800.)));
    cx.run_until_parked();
    Bench {
        fake,
        desk: made.unwrap(),
        cx,
    }
}

fn titles(room: &Room) -> Vec<String> {
    let disk = Disk::new(&room.0);
    let profile = disk.profiles().unwrap().remove(0).id;
    let threads = disk.threads(profile).unwrap().into_iter();
    let heads = threads.flat_map(|thread| {
        let thread = thread.id;
        disk.sessions(Place { profile, thread }).unwrap()
    });
    let mut titles = heads.map(|head| head.title).collect::<Vec<_>>();
    titles.sort();
    titles
}

fn ask() -> Event {
    Event::Ask(Ask {
        id: "a1".into(),
        step: Step::Read("nota.txt".into()),
        detail: "/tmp/nota.txt".into(),
    })
}

#[gpui_kit::test]
fn enter_breaks_the_line_and_ctrl_enter_sends(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_input("ação");
    desk.cx.simulate_keystrokes("enter");
    assert!(desk.sent().is_empty());
    desk.write("coração");
    assert_eq!(desk.sent(), ["ação\ncoração"]);
    desk.say(Event::Text("olá".into()));
    desk.say(Event::Done);
    assert_eq!(desk.turns(), ["ação\ncoração", "olá"]);
}

#[gpui_kit::test]
fn text_written_during_a_reply_goes_next(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.write("dois");
    assert_eq!(desk.sent(), ["um"]);
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um", "dois"]);
}

#[gpui_kit::test]
fn the_stop_button_stops_and_the_queue_waits(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.write("dois");
    desk.click("stop");
    assert_eq!(desk.fake.0.borrow().stops, 1);
    desk.say(Event::Stopped);
    assert_eq!(desk.sent(), ["um"]);
    desk.pick(0);
    desk.click("resume");
    assert_eq!(desk.sent(), ["um", "dois"]);
}

#[gpui_kit::test]
fn a_waiting_topic_is_listed_and_opens_before_it_goes(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1800.), px(900.)));
    desk.cx.run_until_parked();
    desk.write("um");
    desk.write("dois");
    desk.write("três");
    assert_eq!(
        desk.list(),
        [
            ("três".into(), "na fila".into(), true),
            ("dois".into(), "na fila".into(), true),
            ("um".into(), "trabalhando".into(), false),
        ]
    );
    let waiting = ("waiting", 0usize);
    assert!(desk.shows(("entry", 0usize)) && !desk.shows(waiting));
    desk.click(("index", 0usize));
    assert!(desk.shows(waiting) && !desk.shows("resume"));
    assert!(!desk.shows(("entry", 0usize)));
    desk.say(Event::Stopped);
    assert_eq!(desk.list()[0].1, "pendente");
    desk.click("resume");
    assert_eq!(desk.sent(), ["um", "três"]);
    assert!(desk.shows(("entry", 1usize)) && !desk.shows(waiting));

    desk.click(("index", 0usize));
    assert!(desk.shows(waiting));
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um", "três", "dois"]);
    assert!(desk.shows(("entry", 2usize)) && !desk.shows(waiting));
    assert!(desk.list().iter().all(|(_, _, held)| !held));
}

#[gpui_kit::test]
fn typing_over_a_waiting_topic_starts_another(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.write("dois");
    desk.pick(0);
    assert!(desk.shows(("waiting", 0usize)) && !desk.shows("send"));
    desk.cx.simulate_keystrokes("t");
    assert!(desk.shows("send"));
    assert_eq!(desk.draft(), "t");
}

#[gpui_kit::test]
fn escape_stops_only_while_working(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_keystrokes("escape");
    assert_eq!(desk.fake.0.borrow().stops, 0);
    desk.write("um");
    desk.cx.simulate_keystrokes("escape");
    assert_eq!(desk.fake.0.borrow().stops, 1);
}

#[gpui_kit::test]
fn escape_takes_back_a_first_message_before_it_goes(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_input("um");
    desk.cx.simulate_keystrokes("ctrl-enter");
    assert!(desk.shows(("waiting", 0usize)) && !desk.shows("send"));
    assert_eq!(desk.list(), [("um".into(), "enviando".into(), true)]);
    assert_eq!(desk.draft(), "");
    desk.cx.simulate_keystrokes("escape");
    desk.pass();
    assert!(desk.sent().is_empty() && desk.turns().is_empty());
    assert_eq!(desk.draft(), "um");
    assert!(desk.shows("send") && desk.list().is_empty());
    desk.cx.simulate_input(" e meio");
    desk.send();
    assert_eq!(desk.sent(), ["um e meio"]);
    assert_eq!(desk.fake.0.borrow().stops, 0);
}

#[gpui_kit::test]
fn escape_takes_back_an_answer_to_its_own_field(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.cx.simulate_keystrokes("ctrl-enter escape");
    assert_eq!(desk.fake.0.borrow().stops, 0);
    assert!(!desk.shows(("waiting", 0usize)) && desk.shows(("answer-send", 0usize)));
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um"]);
    desk.cx.simulate_keystrokes("ctrl-enter escape");
    desk.pass();
    assert_eq!(desk.sent(), ["um"]);
    desk.send();
    assert_eq!(desk.sent(), ["um", "dois"]);
    desk.cx.simulate_keystrokes("escape");
    assert_eq!(desk.fake.0.borrow().stops, 1);
}

#[gpui_kit::test]
fn a_reply_that_ends_waits_for_the_message_on_hold(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.cx.simulate_keystrokes("ctrl-enter");
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um"]);
    desk.pass();
    assert_eq!(desk.sent(), ["um", "dois"]);
}

#[gpui_kit::test]
fn a_second_message_lets_the_first_go(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_input("um");
    desk.cx.simulate_keystrokes("ctrl-enter");
    desk.fresh();
    desk.cx.simulate_input("dois");
    desk.cx.simulate_keystrokes("ctrl-enter escape");
    desk.pass();
    assert_eq!(desk.sent(), ["um"]);
    assert_eq!(desk.draft(), "dois");
}

#[gpui_kit::test]
fn a_message_leaves_the_queue_and_comes_back_to_the_field(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1800.), px(900.)));
    desk.cx.run_until_parked();
    desk.write("um");
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.send();
    desk.cx.simulate_input("três");
    desk.send();
    desk.cx.simulate_input("quatro");
    desk.click(("withdraw", 0usize));
    assert!(desk.shows(("waiting", 0usize)) && !desk.shows(("waiting", 1usize)));
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um", "três"]);
    desk.say(Event::Done);
    desk.send();
    assert_eq!(desk.sent(), ["um", "três", "dois\n\nquatro"]);

    desk.fresh();
    desk.write("cinco");
    desk.click(("index", 0usize));
    desk.click(("withdraw", 0usize));
    assert_eq!(desk.draft(), "cinco");
    assert!(desk.shows("send"));
    desk.say(Event::Done);
    assert_eq!(desk.sent().len(), 3);
}

#[gpui_kit::test]
fn a_message_on_hold_survives_closing_the_app(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_input("um");
    desk.cx.simulate_keystrokes("ctrl-enter");
    let session = desk.at().id();
    desk.sheet(|sheet, cx| sheet.leave(cx));
    desk.pass();
    assert!(desk.sent().is_empty());
    let mut again = open(&room, cx);
    again.click(ElementId::Uuid(session));
    assert!(again.shows("resume"));
    again.click("resume");
    assert_eq!(again.sent(), ["um"]);
}

#[gpui_kit::test]
fn a_permission_is_answered_by_its_buttons(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("leia");
    desk.say(ask());
    desk.click("allow");
    desk.say(ask());
    desk.click("deny");
    let answers = desk.fake.0.borrow().answers.clone();
    assert_eq!(answers, [("a1".into(), true), ("a1".into(), false)]);
}

#[gpui_kit::test]
fn a_closed_agent_is_opened_again(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Closed);
    desk.write("dois");
    let sent = desk.sent();
    assert_eq!(sent.len(), 2);
    assert!(sent[1].contains("Não o retome aqui") && sent[1].ends_with("dois"));
}

#[gpui_kit::test]
fn a_conversation_survives_closing_the_app(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("Quero vender café");
    desk.say(Event::Text("Comece pequeno.".into()));
    desk.say(Event::Done);
    let spot = desk.at();

    let mut desk = open(&room, cx);
    assert_eq!(desk.at(), Spot::Thread(spot.thread()));
    desk.click(ElementId::Uuid(spot.id()));
    assert_eq!(desk.turns(), ["Quero vender café", "Comece pequeno."]);
}

#[gpui_kit::test]
fn a_draft_survives_leaving_and_closing(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_input("metade de uma ideia");
    let spot = desk.at();
    desk.click(ElementId::Uuid(spot.thread()));
    let mut desk = open(&room, cx);
    desk.click(ElementId::Uuid(spot.id()));
    assert_eq!(desk.draft(), "metade de uma ideia");
}

#[gpui_kit::test]
fn an_untouched_session_leaves_nothing_behind(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let spot = desk.at();
    desk.click(ElementId::Uuid(spot.thread()));
    let sessions = desk.desk.read_with(desk.cx, |desk, _| {
        let place = desk.library.place(spot.thread());
        desk.library.store.sessions(place).unwrap().len()
            + desk.library.shelf(spot.thread()).unwrap().heads.len()
    });
    assert_eq!(sessions, 0);
}

#[gpui_kit::test]
fn a_new_thread_is_named_in_place(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.click("new-thread");
    desk.cx.simulate_input("Loja de café");
    desk.cx.simulate_keystrokes("enter");
    assert_eq!(desk.names(), ["Sem título", "Loja de café"]);
    desk.write("oi");
    assert_eq!(desk.sent(), ["oi"]);
}

#[gpui_kit::test]
fn a_reply_that_ends_out_of_sight_waits_for_you(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let first = desk.at().id();
    desk.cx.simulate_keystrokes("ctrl-n");
    desk.say(Event::Done);
    let unseen = |desk: &mut Bench| {
        desk.desk
            .read_with(desk.cx, |desk, cx| desk.fleet.read(cx).unseen(first))
    };
    assert!(unseen(&mut desk));
    desk.click(ElementId::Uuid(first));
    assert!(!unseen(&mut desk));
}

#[gpui_kit::test]
fn pasting_and_typing_reach_the_text_from_anywhere(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("resposta".into()));
    desk.say(Event::Done);
    desk.click(("entry", 0usize));
    desk.cx
        .write_to_clipboard(ClipboardItem::new_string("colado".into()));
    desk.cx.simulate_keystrokes("ctrl-v");
    desk.click(("entry", 0usize));
    desk.cx.simulate_keystrokes("a");
    desk.send();
    assert_eq!(desk.turns()[2], "coladoa");
}

#[gpui_kit::test]
fn the_right_button_copies_a_whole_message(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("copie isto");
    desk.cx.update(|window, cx| {
        window.render_frame(cx);
        window.right_click(("entry", 0usize), cx);
    });
    desk.cx.run_until_parked();
    desk.cx.simulate_keystrokes("down enter");
    desk.cx.run_until_parked();
    let copied = desk.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("copie isto"));
}

#[gpui_kit::test]
fn selected_text_is_copied_with_the_keyboard(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("palavra");
    desk.cx.update(|window, cx| {
        window.render_frame(cx);
        let area = window.find(("entry", 0usize)).bounds();
        let from = point(area.left() + px(1.), area.bottom() - px(12.));
        window.drag(from, from + point(px(300.), px(0.)), cx);
    });
    desk.cx.simulate_keystrokes("ctrl-c");
    let copied = desk.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("palavra"));
}

#[gpui_kit::test]
fn the_right_button_pastes_where_you_write(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx
        .write_to_clipboard(ClipboardItem::new_string("colado".into()));
    let spot = desk.cx.update(|window, cx| {
        window.render_frame(cx);
        window.find("send").bounds().origin - point(px(200.), px(100.))
    });
    desk.cx
        .simulate_mouse_down(spot, MouseButton::Right, Modifiers::default());
    desk.cx
        .simulate_mouse_up(spot, MouseButton::Right, Modifiers::default());
    desk.cx.run_until_parked();
    desk.cx.simulate_keystrokes("down down down enter");
    desk.cx.run_until_parked();
    assert_eq!(desk.draft(), "colado");
}

#[gpui_kit::test]
fn a_new_mode_counts_from_the_next_message(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("ok".into()));
    desk.say(Event::Done);
    desk.write("dois");
    desk.say(Event::Done);
    assert_eq!(desk.fake.0.borrow().briefs.len(), 1);

    desk.click("agent-button");
    desk.click(("mode", 0usize));
    desk.cx.simulate_keystrokes("escape");
    desk.write("três");
    let briefs = desk.fake.0.borrow().briefs.clone();
    assert_eq!(briefs.len(), 2);
    assert_eq!(briefs[1].tuning.mode, Mode::Plan);
    assert_eq!(briefs[1].start, Start::Resume);
    assert_eq!(briefs[1].session, briefs[0].session);
}

#[gpui_kit::test]
fn a_reply_stopped_before_any_text_keeps_the_conversation(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Step(Step::Read("nota.txt".into())));
    desk.click("stop");
    desk.say(Event::Stopped);
    let first = desk.fake.0.borrow().briefs[0].session.clone();
    let place = Place {
        profile: desk.profile(),
        thread: desk.at().thread(),
    };
    let saved = Disk::new(&room.0).sessions(place).unwrap();
    let link = saved[0].link.clone().unwrap();
    assert_eq!((link.agent.as_str(), &link.id), ("fake", &first));

    desk.click("agent-button");
    desk.click(("mode", 0usize));
    desk.cx.simulate_keystrokes("escape");
    desk.write("dois");
    let briefs = desk.fake.0.borrow().briefs.clone();
    assert_eq!(briefs.len(), 2);
    assert_eq!(briefs[1].start, Start::Resume);
    assert_eq!(briefs[1].session, first);
}

#[gpui_kit::test]
fn an_approved_plan_leaves_the_planning_mode(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.click("agent-button");
    desk.click(("mode", 0usize));
    desk.cx.simulate_keystrokes("escape");
    desk.write("planeje");
    desk.say(Event::Text("Plano".into()));
    desk.say(Event::Ask(Ask {
        id: "p".into(),
        step: Step::Plan,
        detail: "1. fazer".into(),
    }));
    desk.click("allow");
    desk.say(Event::Done);
    desk.write("segue");
    assert_eq!(desk.fake.0.borrow().briefs.len(), 1);
}

#[gpui_kit::test]
fn a_profile_has_its_own_threads_and_manner(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("código");
    desk.say(Event::Text("ok".into()));
    desk.say(Event::Done);
    let (first, spot) = (desk.profile(), desk.at());

    desk.click("persona");
    desk.click("new-profile");
    desk.cx.simulate_input("Design");
    desk.cx.simulate_keystrokes("enter");
    desk.cx.run_until_parked();
    let second = desk.profile();
    assert_ne!(first, second);
    assert_eq!((desk.names().len(), desk.at()), (0, Spot::Nowhere));
    desk.click("first-thread");
    desk.cx.simulate_keystrokes("enter");
    desk.cx.run_until_parked();
    desk.write("cores");
    assert_eq!(desk.turns(), ["cores"]);

    desk.click("persona");
    desk.click(ElementId::Uuid(first));
    assert_eq!(desk.at(), spot);
    assert_eq!(desk.turns(), ["código", "ok"]);

    desk.click("persona");
    desk.click(ElementId::Uuid(second));
    let mut desk = open(&room, cx);
    assert_eq!(desk.profile(), second);
}

#[gpui_kit::test]
fn a_reply_reaches_a_session_of_another_profile(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("código");
    let first = desk.profile();
    desk.click("persona");
    desk.click("new-profile");
    desk.cx.simulate_input("Design");
    desk.cx.simulate_keystrokes("enter");
    desk.say(Event::Text("terminei".into()));
    desk.say(Event::Done);
    desk.click("persona");
    desk.click(ElementId::Uuid(first));
    assert_eq!(desk.turns(), ["código", "terminei"]);
}

#[gpui_kit::test]
fn the_newest_exchange_is_on_top(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("primeira");
    desk.say(Event::Text("resposta um".into()));
    desk.say(Event::Done);
    let field = desk.top(("entry", 0usize));
    desk.write("segunda");
    desk.say(Event::Text("resposta dois\n\n".repeat(2)));
    desk.say(Event::Done);
    assert_eq!(desk.top(("entry", 2usize)), field);
    assert!(desk.top(("entry", 2usize)) < desk.top(("entry", 3usize)));
    assert!(!desk.shows(("entry", 0usize)));
}

#[gpui_kit::test]
fn reading_an_old_exchange_is_not_pushed_by_a_new_reply(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    for _ in 0..4 {
        desk.write("pergunta");
        desk.say(Event::Text("linha\n\n".repeat(20)));
        desk.say(Event::Done);
    }
    desk.write("mais uma");
    desk.pick(2);
    desk.roll(300.);
    let before = desk.top(("entry", 5usize));
    desk.say(Event::Text("linha\n\n".repeat(30)));
    desk.say(Event::Done);
    assert_eq!(desk.top(("entry", 5usize)), before);
}

#[gpui_kit::test]
fn a_topic_opens_at_its_end(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    for _ in 0..2 {
        desk.write("pergunta");
        desk.say(Event::Text("linha\n\n".repeat(60)));
        desk.say(Event::Done);
    }
    let ends = |desk: &mut Bench, first: usize| {
        desk.frames(2);
        let answer = desk.top(("answer", first));
        assert!(
            answer > px(500.) && answer < desk.top("agent-button"),
            "{answer:?}"
        );
    };
    desk.pick(1);
    ends(&mut desk, 0);
    desk.pick(0);
    ends(&mut desk, 2);

    desk.roll(300.);
    let before = desk.top(("entry", 3usize));
    desk.say(Event::Woke);
    desk.say(Event::Text("linha\n\n".repeat(30)));
    desk.say(Event::Done);
    desk.frames(2);
    assert_eq!(desk.top(("entry", 3usize)), before);

    let spot = desk.at();
    let mut desk = open(&room, desk.cx);
    desk.visit(spot);
    ends(&mut desk, 2);
}

#[gpui_kit::test]
fn the_page_scrolls_past_its_end(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("pergunta");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Done);
    desk.roll(-9000.);
    let answer = desk.top(("answer", 0usize));
    assert!(answer > px(200.) && answer < px(450.), "{answer:?}");
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("mais");
    desk.frames(2);
    assert_eq!(desk.top(("answer", 0usize)), answer);
}

#[gpui_kit::test]
fn a_narrow_window_has_a_stop_for_each_topic(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    for text in ["primeira", "segunda"] {
        desk.write(text);
        desk.say(Event::Text("resposta".into()));
        desk.say(Event::Done);
    }
    assert!(desk.shows(("entry", 3usize)));
    assert!(!desk.shows(("entry", 1usize)));
    desk.pick(1);
    assert!(desk.shows(("entry", 1usize)) && !desk.shows(("entry", 3usize)));
    desk.pick(0);
    assert!(desk.shows(("entry", 3usize)) && !desk.shows(("entry", 1usize)));
}

#[gpui_kit::test]
fn the_keyboard_starts_a_topic_and_escape_gives_up(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("resposta".into()));
    desk.say(Event::Done);
    let session = desk.at();
    desk.cx.simulate_keystrokes("ctrl-alt-n");
    assert!(!desk.shows(("entry", 1usize)));
    desk.cx.simulate_keystrokes("escape");
    assert!(desk.shows(("entry", 1usize)));
    desk.click(("answer", 0usize));
    desk.cx.simulate_keystrokes("ctrl-alt-n");
    desk.cx.simulate_input("outro assunto");
    desk.send();
    assert_eq!(
        (desk.at(), desk.turns()[2].as_str()),
        (session, "outro assunto")
    );
    assert!(desk.shows(("entry", 2usize)) && !desk.shows(("entry", 1usize)));

    desk.visit(Spot::Thread(session.thread()));
    desk.cx.simulate_keystrokes("ctrl-alt-n");
    assert_eq!(desk.at(), Spot::Thread(session.thread()));
}

#[gpui_kit::test]
fn a_reply_being_read_does_not_fold(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.write("dois");
    desk.say(Event::Text("linha\n\n".repeat(40)));
    desk.cx.update(|window, cx| {
        window.render_frame(cx);
        let delta = ScrollDelta::Pixels(point(px(0.), px(400.)));
        window.scroll(("entry", 1usize), delta, cx);
    });
    let before = desk.top(("entry", 1usize));
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["um", "dois"]);
    assert!((desk.top(("entry", 1usize)) - before).abs() < px(40.));
}

#[gpui_kit::test]
fn a_permission_shows_below_the_reply_even_when_it_is_long(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(ask());
    desk.frames(2);
    desk.sheet(|sheet, cx| sheet.reveal(cx));
    desk.frames(2);
    let allow = desk.top("allow");
    assert!(
        allow > px(0.) && allow < desk.top("agent-button"),
        "{allow:?}"
    );
    assert!(allow < px(800.), "{allow:?}");
}

#[gpui_kit::test]
fn a_long_command_scrolls_inside_its_permission(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Ask(Ask {
        id: "a1".into(),
        step: Step::Run("Editar".into()),
        detail: "sed -i arquivo\n".repeat(200),
    }));
    desk.frames(3);
    let detail = ElementId::Name("detail-a1".into());
    let place = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(detail.clone()).bounds()
        })
    };
    let before = place(&mut desk);
    assert!(before.size.height <= px(200.), "{before:?}");
    let allow = desk.top("allow");
    assert!(allow > before.bottom() && allow < desk.top("agent-button"));
    let scroll = |desk: &mut Bench, by: f32| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
            window.scroll(detail.clone(), delta, cx);
        });
        desk.frames(2);
    };
    scroll(&mut desk, 100.);
    assert!(place(&mut desk).top() > before.top());
    scroll(&mut desk, -100.);
    let middle = place(&mut desk);
    scroll(&mut desk, -100.);
    assert_eq!(place(&mut desk), middle);
}

#[gpui_kit::test]
fn a_permission_does_not_pull_who_reads_old_text(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Done);
    desk.write("dois");
    desk.pick(1);
    desk.roll(300.);
    let before = desk.top(("entry", 1usize));
    desk.say(ask());
    desk.frames(3);
    assert_eq!(desk.top(("entry", 1usize)), before);
    assert!(!desk.shows("allow"));
    desk.click("request-allow");
    assert_eq!(desk.fake.0.borrow().answers, [("a1".to_owned(), true)]);
    assert!(!desk.shows("request-allow"));
    assert_eq!(desk.top(("entry", 1usize)), before);
}

#[gpui_kit::test]
fn a_paused_reply_goes_on_where_it_was(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("metade".into()));
    desk.click("pause");
    desk.say(Event::Stopped);
    assert_eq!(desk.fake.0.borrow().stops, 1);
    desk.click("proceed");
    assert_eq!(desk.sent().len(), 2);
    desk.say(Event::Text("resto".into()));
    desk.say(Event::Done);
    assert_eq!(desk.turns(), ["um", "metade\n\nresto"]);
}

#[gpui_kit::test]
fn an_attached_file_is_told_once_and_read_without_asking(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.sheet(|sheet, cx| sheet.take(vec!["/etc/hostname".into()], cx));
    desk.write("um");
    assert!(desk.sent()[0].contains("- /etc/hostname"));
    assert!(desk.sent()[0].ends_with("um"));
    assert_eq!(desk.turns(), ["um"]);
    let read = |path: &str| {
        Event::Ask(Ask {
            id: path.into(),
            step: Step::Read("arquivo".into()),
            detail: path.into(),
        })
    };
    desk.say(read("/etc/hostname"));
    desk.say(read("/etc/passwd"));
    let answers = desk.fake.0.borrow().answers.clone();
    assert_eq!(answers, [("/etc/hostname".into(), true)]);
    assert!(desk.shows("allow"));
    desk.click("deny");
    desk.say(Event::Done);
    desk.write("dois");
    assert_eq!(desk.sent()[1], "dois");
}

#[gpui_kit::test]
fn sessions_of_a_thread_know_each_other(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("cuido do reembolso");
    desk.cx.simulate_keystrokes("ctrl-n");
    desk.write("cuido do pix");
    desk.say(Event::Call(Call {
        id: "c1".into(),
        tool: Tool::Peers,
    }));
    let told = desk.fake.0.borrow().told.clone();
    assert_eq!(told.len(), 1);
    assert!(
        told[0].contains("cuido do reembolso (trabalhando agora"),
        "{told:?}"
    );
    assert!(!told[0].contains("pix"));
}

#[gpui_kit::test]
fn a_reply_cut_by_closing_the_app_is_kept(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("metade".into()));
    let session = desk.at().id();
    desk.sheet(|sheet, cx| sheet.leave(cx));
    let mut desk = open(&room, cx);
    desk.click(ElementId::Uuid(session));
    assert_eq!(desk.turns(), ["um", "metade"]);
}

#[gpui_kit::test]
fn an_answer_goes_on_in_its_topic(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    for text in ["som", "testes"] {
        desk.write(text);
        desk.say(Event::Text("certo".into()));
        desk.say(Event::Done);
    }
    desk.click(("answer", 2usize));
    desk.write("roda de novo");
    desk.say(Event::Text("rodei".into()));
    desk.say(Event::Done);
    assert_eq!(desk.sent()[2], "roda de novo");
    assert!(!desk.shows(("entry", 0usize)));
    assert!(desk.top(("entry", 2usize)) < desk.top(("entry", 4usize)));
    assert!(desk.top(("entry", 5usize)) < desk.top(("answer", 2usize)));

    desk.pick(1);
    desk.click(("answer", 0usize));
    desk.write("e o trovão?");
    assert!(desk.sent()[3].contains("começou com: som"));
    desk.say(Event::Done);
    assert!(!desk.shows(("entry", 2usize)));
    assert!(desk.shows(("entry", 0usize)));
    assert!(desk.shows(("entry", 6usize)));
}

#[gpui_kit::test]
fn an_answer_draft_survives_closing(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("som");
    desk.say(Event::Text("certo".into()));
    desk.say(Event::Done);
    let session = desk.at().id();
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("metade");
    desk.sheet(|sheet, cx| sheet.leave(cx));
    let mut desk = open(&room, cx);
    desk.click(ElementId::Uuid(session));
    desk.click(("answer", 0usize));
    desk.cx.simulate_keystrokes("end");
    desk.send();
    assert_eq!(desk.sent(), ["metade"]);
}

#[gpui_kit::test]
fn an_answer_written_during_work_waits_in_its_topic(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("som");
    desk.say(Event::Text("certo".into()));
    desk.click(("answer", 0usize));
    desk.write("e agora?");
    assert_eq!(desk.sent(), ["som"]);
    desk.say(Event::Done);
    assert_eq!(desk.sent(), ["som", "e agora?"]);
    assert_eq!(desk.turns(), ["som", "certo", "e agora?"]);
}

impl Bench<'_> {
    fn propose(&mut self, name: &str, text: &str) -> String {
        self.say(Event::Call(Call {
            id: "c1".into(),
            tool: Tool::Propose {
                name: name.into(),
                text: text.into(),
            },
        }));
        self.fake.0.borrow().told.last().unwrap().clone()
    }

    fn contexts(&mut self) -> Vec<Note> {
        let thread = self.at().thread();
        self.desk.read_with(self.cx, |desk, _| {
            let shelf = desk.library.shelf(thread);
            shelf.map_or(Vec::new(), |shelf| shelf.contexts.clone())
        })
    }

    fn visit(&mut self, spot: Spot) {
        let desk = self.desk.clone();
        self.cx
            .update(|window, cx| desk.update(cx, |desk, cx| desk.go(spot, window, cx)));
        self.cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn an_approved_context_is_turned_on_and_told(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    let told = desk.propose("Frete", "Grátis acima de 100.");
    assert!(told.contains("esperando a aprovação"), "{told}");
    assert!(!desk.contexts()[0].settled());
    desk.say(Event::Done);
    desk.click("accept");
    assert_eq!(desk.contexts()[0].text, "Grátis acima de 100.");
    assert!(!desk.shows("accept"));
    desk.write("segue");
    let sent = desk.sent()[1].clone();
    assert!(sent.contains("aprovou"), "{sent}");
    assert!(sent.contains("Contexto \"Frete\":\nGrátis"), "{sent}");
    desk.say(Event::Done);
    desk.write("mais");
    assert_eq!(desk.sent()[2], "mais");
}

#[gpui_kit::test]
fn a_refused_new_context_leaves_nothing(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    desk.propose("Frete", "Grátis.");
    desk.say(Event::Done);
    desk.click("refuse");
    assert!(desk.contexts().is_empty());
    desk.write("segue");
    let sent = desk.sent()[1].clone();
    assert!(sent.contains("recusou"), "{sent}");
    assert!(!sent.contains("Grátis"), "{sent}");
}

#[gpui_kit::test]
fn a_context_is_approved_from_the_board(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    desk.propose("Frete", "Grátis.");
    desk.say(Event::Done);
    let session = desk.at();
    let id = desk.contexts()[0].id;
    desk.visit(Spot::Thread(session.thread()));
    desk.click(ElementId::Uuid(id));
    desk.click("edit");
    desk.cx.simulate_keystrokes("ctrl-end");
    desk.cx.simulate_input(" Só no Sul.");
    desk.click("accept");
    assert_eq!(desk.contexts()[0].text, "Grátis. Só no Sul.");
    desk.visit(session);
    desk.sheet(|sheet, _| assert!(sheet.uses(id)));
    desk.write("segue");
    assert!(desk.sent()[1].contains("Só no Sul."));
}

#[gpui_kit::test]
fn a_context_that_is_off_is_not_told_nor_changed(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    desk.propose("Frete", "Grátis.");
    desk.say(Event::Done);
    desk.click("accept");
    let id = desk.contexts()[0].id;
    desk.cx.simulate_keystrokes("ctrl-n");
    desk.write("outra");
    assert_eq!(desk.sent()[1], "outra");
    let told = desk.propose("frete", "Pago.");
    assert!(told.contains("desligado"), "{told}");
    assert_eq!(desk.contexts()[0].proposal, None);
    desk.sheet(|sheet, cx| sheet.toggle(id, true, cx));
    desk.say(Event::Done);
    desk.write("agora sim");
    assert!(desk.sent()[2].contains("Grátis."));
}

#[gpui_kit::test]
fn a_context_is_edited_asked_for_and_thrown_away(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    desk.propose("Frete", "Grátis.");
    desk.say(Event::Done);
    desk.click("accept");
    let id = desk.contexts()[0].id;
    let board = Spot::Thread(desk.at().thread());
    desk.visit(board);
    desk.click(ElementId::Uuid(id));
    desk.click("write");
    desk.cx.simulate_keystrokes("ctrl-end");
    desk.cx.simulate_input(" Sempre.");
    desk.click("save");
    assert_eq!(desk.contexts()[0].text, "Grátis. Sempre.");
    desk.click("request");
    assert_eq!(desk.draft(), "Muda o contexto Frete: ");
    desk.sheet(|sheet, _| assert!(sheet.uses(id)));
    desk.visit(board);
    desk.click(ElementId::Uuid(id));
    desk.click("discard");
    desk.click("ok");
    assert!(desk.contexts().is_empty());
}

#[gpui_kit::test]
fn a_context_proposed_from_another_profile_stays_there(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("salva isso");
    let (first, session) = (desk.profile(), desk.at());
    desk.click("persona");
    desk.click("new-profile");
    desk.cx.simulate_input("Design");
    desk.cx.simulate_keystrokes("enter");
    desk.propose("Frete", "Grátis.");
    assert!(desk.contexts().is_empty());
    let place = Place {
        profile: first,
        thread: session.thread(),
    };
    assert_eq!(Disk::new(&room.0).contexts(place).unwrap().len(), 1);
    desk.click("persona");
    desk.click(ElementId::Uuid(first));
    assert_eq!(desk.contexts()[0].name, "Frete");
}

fn errand(news: News) -> Event {
    Event::Errand("t1".into(), news)
}

#[gpui_kit::test]
fn a_background_agent_asks_and_reports_while_you_go_on(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("compare os bancos");
    desk.say(errand(News::Began(Kind::Agent, "Comparar bancos".into())));
    desk.say(Event::Text("Abri um agente.".into()));
    desk.say(Event::Done);
    desk.say(errand(News::Ask(Ask {
        id: "a9".into(),
        step: Step::Run("Baixar taxas".into()),
        detail: "curl".into(),
    })));
    desk.click("allow");
    assert_eq!(desk.fake.0.borrow().answers, [("a9".to_owned(), true)]);
    assert!(!desk.shows("allow"));
    desk.write("enquanto isso");
    desk.say(Event::Done);
    desk.say(errand(News::Ended(End::Done(
        "O banco B cobra menos.".into(),
    ))));
    desk.say(Event::Woke);
    desk.say(Event::Text("O banco B ganhou.".into()));
    desk.say(Event::Done);
    assert_eq!(desk.turns().last().unwrap(), "O banco B ganhou.");
    assert!(!desk.shows(("errand", 0usize)));
    desk.pick(0);
    assert!(desk.shows(("errand", 0usize)));
    let mut desk = open(&room, desk.cx);
    let spot = desk.desk.read_with(desk.cx, |desk, _| {
        let shelf = &desk.library.shelves[0];
        Spot::Session(shelf.thread.id, shelf.heads[0].id)
    });
    desk.visit(spot);
    assert_eq!(desk.turns().len(), 4);
}

#[gpui_kit::test]
fn a_background_agent_stops_alone(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("compare os bancos");
    desk.say(errand(News::Began(Kind::Agent, "Comparar bancos".into())));
    desk.say(Event::Done);
    desk.click(("errand-end", 0usize));
    assert_eq!(desk.fake.0.borrow().ended, ["t1"]);
    desk.say(errand(News::Ended(End::Stopped)));
    assert!(!desk.shows(("errand-end", 0usize)));
}

#[gpui_kit::test]
fn a_background_process_shows_while_it_runs(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("compile");
    desk.say(errand(News::Began(Kind::Process, "Compilar".into())));
    desk.say(Event::Done);
    let sign = |desk: &mut Bench| {
        let session = desk.at().id();
        desk.desk
            .read_with(desk.cx, |desk, cx| desk.sign(session, cx))
    };
    assert!(sign(&mut desk) == super::Sign::Working);
    assert!(desk.shows(("errand", 0usize)));
    desk.click(("errand-end", 0usize));
    assert_eq!(desk.fake.0.borrow().ended, ["t1"]);
    desk.say(errand(News::Ended(End::Stopped)));
    assert!(!desk.shows(("errand", 0usize)));
    assert!(sign(&mut desk) != super::Sign::Working);
}

fn branched<'a>(room: &Room, cx: &'a mut TestAppContext) -> (Bench<'a>, Spot) {
    let mut desk = open(room, cx);
    desk.write("quero Pix");
    desk.say(Event::Text("O banco avisa.".into()));
    desk.say(Event::Done);
    let parent = desk.at();
    desk.click("branch");
    (desk, parent)
}

#[gpui_kit::test]
fn a_crowded_conversation_goes_on_in_another_session(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("quero Pix");
    desk.say(Event::Text("O banco avisa.".into()));
    assert!(!desk.shows("load"));
    desk.say(Event::Used(79));
    desk.say(Event::Room(100));
    desk.say(Event::Done);
    assert!(desk.shows("load") && !desk.shows("migrate"));
    desk.say(Event::Used(80));
    assert!(desk.shows("migrate") && desk.shows(("answer", 0usize)));
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("e o estorno?");
    desk.send();
    desk.say(Event::Used(80));
    assert!(!desk.shows("migrate"));
    desk.say(Event::Full);
    assert!(desk.shows("migrate") && !desk.shows("retake"));
    assert!(!desk.shows(("answer", 0usize)));

    let full = desk.at();
    let mut desk = open(&room, cx);
    desk.click(ElementId::Uuid(full.id()));
    desk.click("migrate");
    assert_ne!(desk.at(), full);
    assert_eq!(desk.draft(), "e o estorno?");
    assert!(!desk.shows("load"));
    desk.send();
    let last = desk.fake.0.borrow().briefs.last().unwrap().clone();
    assert_eq!(last.start, Start::New);
    let sent = desk.sent().last().unwrap().clone();
    assert!(sent.contains("O banco avisa."), "{sent}");
    assert_eq!(sent.matches("e o estorno?").count(), 1, "{sent}");
    desk.say(Event::Used(10));
    assert!(desk.shows("load") && !desk.shows("migrate"));
    desk.say(Event::Text("Volta em um dia.".into()));
    desk.say(Event::Done);
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("certo");
    desk.send();
    assert_eq!(desk.sent().last().unwrap(), "certo");
}

#[gpui_kit::test]
fn the_title_bar_opens_a_branch_of_the_session(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    assert!(!desk.shows("branch"));
    desk.write("quero Pix");
    desk.say(Event::Text("O banco avisa.".into()));
    desk.say(Event::Done);
    let parent = desk.at();
    assert!(desk.top("branch") < px(40.));
    desk.click("branch");
    assert_ne!(desk.at(), parent);
    desk.click("close");
    desk.visit(Spot::Thread(parent.thread()));
    assert!(!desk.shows("branch"));
}

#[gpui_kit::test]
fn a_branch_copies_the_conversation_and_leaves_it_alone(cx: &mut TestAppContext) {
    let room = Room::new();
    let (mut desk, parent) = branched(&room, cx);
    assert_ne!(desk.at(), parent);
    desk.write("e se não avisar?");
    let briefs = desk.fake.0.borrow().briefs.clone();
    assert_eq!(briefs[1].start, whole(&briefs[0].session));
    let sent = desk.sent()[1].clone();
    assert!(sent.contains("subsessão temporária"), "{sent}");
    let rails = desk.cx.update(|window, _| window.find_all("rail").len());
    assert_eq!(rails, 1);
    desk.say(Event::Text("Confere a cada minuto.".into()));
    desk.say(Event::Done);
    desk.write("certo?");
    assert_eq!(desk.sent()[2], "certo?");
    desk.say(Event::Text("Certo.".into()));
    desk.say(Event::Done);
    desk.click("close");
    assert_eq!(desk.at(), parent);
    assert_eq!(desk.turns(), ["quero Pix", "O banco avisa."]);
}

fn answer(desk: &mut Bench, text: &str, mark: &str) {
    desk.say(Event::Text(text.into()));
    desk.say(Event::Mark(mark.into()));
    desk.say(Event::Done);
}

fn reply(desk: &mut Bench, index: usize, text: &str) {
    desk.click(("answer", index));
    desk.cx.simulate_input(text);
    desk.send();
}

#[gpui_kit::test]
fn a_fork_goes_another_way_from_an_earlier_answer(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("quero Pix");
    answer(&mut desk, "Aviso ou pergunta.", "m1");
    reply(&mut desk, 0, "vai de aviso");
    answer(&mut desk, "Feito.", "m2");
    let main = desk.at();
    let own = desk.fake.0.borrow().briefs[0].session.clone();

    desk.sheet(|_, cx| cx.emit(session::Noted::Fork(1)));
    let fork = desk.at();
    assert_ne!(fork, main);
    assert_eq!(desk.turns(), ["quero Pix", "Aviso ou pergunta."]);
    assert!(desk.shows("trunk"));
    assert_eq!(titles(&room), ["quero Pix", "quero Pix"]);

    reply(&mut desk, 0, "sem aviso");
    let start = desk.fake.0.borrow().briefs.last().unwrap().start.clone();
    let from = Start::Fork {
        from: own,
        mark: Some("m1".into()),
    };
    assert_eq!(start, from);
    assert_eq!(desk.sent().last().unwrap(), "sem aviso");
    answer(&mut desk, "Pergunto.", "m3");
    assert_eq!(titles(&room), ["quero Pix", "sem aviso"]);

    desk.sheet(|_, cx| cx.emit(session::Noted::Fork(3)));
    assert_eq!(desk.turns().len(), 4);
    desk.click("trunk");
    assert_eq!(desk.at(), fork);
    desk.click("trunk");
    assert_eq!(desk.at(), main);
    assert_eq!(desk.turns().len(), 4);

    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.discard(main, window, cx));
    });
    desk.visit(fork);
    assert_eq!(desk.turns()[3], "Pergunto.");
    desk.click("trunk");
    assert_eq!(desk.at(), fork);
}

#[gpui_kit::test]
fn a_fork_without_a_mark_finds_it_or_tells_what_was_said(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    picking(&mut desk);
    desk.click(("past", 1usize));
    desk.click("take");
    desk.sheet(|_, cx| cx.emit(session::Noted::Fork(1)));
    reply(&mut desk, 0, "outro chá");
    let start = desk.fake.0.borrow().briefs.last().unwrap().start.clone();
    assert_eq!(start, Start::New);
    let sent = desk.sent().last().unwrap().clone();
    assert!(sent.contains("resposta cha"), "{sent}");
    assert_eq!(sent.matches("outro chá").count(), 1, "{sent}");
}

#[gpui_kit::test]
fn an_unused_branch_leaves_nothing_and_a_session_takes_its_branches(cx: &mut TestAppContext) {
    let room = Room::new();
    let (mut desk, parent) = branched(&room, cx);
    let heads = |desk: &mut Bench| {
        desk.desk.read_with(desk.cx, |desk, _| {
            let shelf = &desk.library.shelves[0];
            (shelf.heads.len(), shelf.mains().count())
        })
    };
    assert_eq!(heads(&mut desk), (2, 1));
    desk.click("close");
    assert_eq!((desk.at(), heads(&mut desk)), (parent, (1, 1)));
    desk.click("branch");
    desk.write("fica");
    let branch = desk.at();
    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.discard(branch, window, cx));
    });
    assert_eq!((desk.at(), heads(&mut desk)), (parent, (1, 1)));
    assert_ne!(branch, parent);
    desk.click("branch");
    desk.write("vai junto");
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.discard(parent, window, cx));
    });
    assert_eq!(heads(&mut desk), (0, 0));
    assert_eq!(desk.at(), Spot::Thread(parent.thread()));
}

#[gpui_kit::test]
fn a_branch_of_a_forgotten_conversation_is_told_the_past(cx: &mut TestAppContext) {
    let room = Room::new();
    let (mut desk, _) = branched(&room, cx);
    desk.write("e se não avisar?");
    desk.say(Event::Lost);
    let last = desk.fake.0.borrow().briefs.last().unwrap().clone();
    assert_eq!(last.start, Start::New);
    let sent = desk.sent().last().unwrap().clone();
    assert!(sent.contains("quero Pix"), "{sent}");
    assert!(sent.ends_with("e se não avisar?"), "{sent}");
}

#[gpui_kit::test]
fn a_selected_passage_opens_a_branch_about_it(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("palavra");
    desk.say(Event::Text("ok".into()));
    desk.say(Event::Done);
    desk.cx.update(|window, cx| {
        window.render_frame(cx);
        let area = window.find(("entry", 0usize)).bounds();
        let from = point(area.left() + px(1.), area.bottom() - px(12.));
        window.drag(from, from + point(px(300.), px(0.)), cx);
        window.right_click(("entry", 0usize), cx);
    });
    desk.cx.run_until_parked();
    desk.cx.simulate_keystrokes("up enter");
    desk.cx.run_until_parked();
    desk.write("o que é?");
    let sent = desk.sent()[1].clone();
    assert!(sent.contains("> palavra"), "{sent}");
}

#[gpui_kit::test]
fn a_new_topic_is_an_empty_page_kept_as_a_draft(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1800.), px(900.)));
    desk.cx.run_until_parked();
    assert!(desk.shows("send") && !desk.shows("add-topic"));
    desk.write("um");
    desk.say(Event::Done);
    assert!(!desk.shows("send"));
    desk.click("add-topic");
    assert!(desk.shows("send") && !desk.shows(("entry", 0usize)));
    desk.cx.simulate_input("dois");
    desk.click(("index", 1usize));
    assert!(!desk.shows("send") && desk.shows(("entry", 0usize)));
    assert_eq!(desk.draft(), "dois");
    desk.click(("index", 0usize));
    desk.cx.simulate_keystrokes("end");
    desk.send();
    assert_eq!(desk.sent(), ["um", "dois"]);
    assert!(!desk.shows("send") && desk.shows(("entry", 1usize)));
    desk.click("add-topic");
    desk.cx.simulate_keystrokes("escape");
    assert!(!desk.shows("send") && !desk.shows(("index", 2usize)));
}

#[gpui_kit::test]
fn files_and_folders_are_picked_apart(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let image = PathBuf::from("/tmp/capa.png");
    for (keys, folders) in [("down enter", false), ("down down enter", true)] {
        desk.click("attach");
        desk.cx.simulate_keystrokes(keys);
        desk.cx.run_until_parked();
        let answer = image.clone();
        desk.cx.simulate_path_prompt_response(move |options| {
            assert_eq!((options.files, options.directories), (!folders, folders));
            Some(vec![answer])
        });
        desk.cx.run_until_parked();
    }
    desk.sheet(|sheet, _| assert_eq!(sheet.head().attached, [PathBuf::from("/tmp/capa.png")]));
    desk.write("olha a capa");
    assert!(desk.sent()[0].contains("/tmp/capa.png"));
}

fn guarded(desk: &Bench) -> Vec<bool> {
    let briefs = &desk.fake.0.borrow().briefs;
    briefs.iter().map(|brief| brief.guarded).collect()
}

fn decide(desk: &mut Bench) {
    desk.sheet(|sheet, cx| {
        let tuning = Tuning {
            mode: Mode::Auto,
            ..sheet.tuning().clone()
        };
        sheet.tune(tuning, cx);
    });
}

#[gpui_kit::test]
fn home_warns_once_and_then_asks_only_out_of_auto(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    assert!(desk.shows("accept-home"));
    desk.click("accept-home");
    assert!(!desk.shows("accept-home"));
    desk.write("um");
    desk.say(Event::Done);
    decide(&mut desk);
    desk.write("dois");
    assert_eq!(guarded(&desk), [true, false]);
    let spot = desk.at();
    let mut desk = open(&room, cx);
    desk.click(ElementId::Uuid(spot.id()));
    assert!(!desk.shows("accept-home"));
}

#[gpui_kit::test]
fn sending_below_the_home_warning_accepts_it(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    decide(&mut desk);
    desk.write("um");
    assert!(!desk.shows("accept-home"));
    assert_eq!(guarded(&desk), [false]);
}

#[gpui_kit::test]
fn a_message_from_outside_does_not_accept_the_home(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    decide(&mut desk);
    desk.sheet(|sheet, cx| {
        let post = Post {
            to: Target::Session(sheet.place(), sheet.head().id),
            text: "um".into(),
            agent: None,
            model: None,
            fresh: false,
            wait: false,
        };
        sheet.post(post, Box::new(|_| {}), cx);
    });
    assert_eq!(guarded(&desk), [true]);
    assert!(desk.shows("accept-home"));
}

#[gpui_kit::test]
fn a_folder_picked_in_the_home_warning_ends_it(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.click("settle-folder");
    desk.cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files);
        Some(vec![temp_dir()])
    });
    desk.cx.run_until_parked();
    assert!(!desk.shows("accept-home"));
    desk.write("um");
    assert_eq!(guarded(&desk), [false]);
    assert_eq!(desk.fake.0.borrow().briefs[0].folder, temp_dir());
}

#[gpui_kit::test]
fn a_pasted_image_is_attached_and_named_in_the_text(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let image = Image::from_bytes(ImageFormat::Png, b"png".to_vec());
    desk.cx.write_to_clipboard(ClipboardItem::new_image(&image));
    desk.cx.simulate_input("olha ");
    desk.cx.simulate_keystrokes("ctrl-v");
    desk.write("agora");
    assert_eq!(desk.turns(), ["olha imagem-1.png agora"]);
    let sent = desk.sent()[0].clone();
    assert!(
        sent.replace('\\', "/").contains("/images/imagem-1.png"),
        "{sent}"
    );
    desk.say(Event::Done);
    desk.click(("answer", 0usize));
    desk.cx.simulate_keystrokes("ctrl-v");
    desk.write("e esta");
    assert_eq!(desk.turns()[1], "imagem-2.png e esta");
}

#[gpui_kit::test]
fn a_pasted_image_enters_the_session_only_when_sent(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let image = Image::from_bytes(ImageFormat::Png, b"png".to_vec());
    desk.cx.write_to_clipboard(ClipboardItem::new_image(&image));
    desk.cx
        .simulate_keystrokes("ctrl-v ctrl-a backspace ctrl-v");
    assert_eq!(desk.draft(), "imagem-2.png ");
    desk.sheet(|sheet, _| assert!(sheet.head().attached.is_empty()));
    desk.write("veja");
    let place = Place {
        profile: desk.profile(),
        thread: desk.at().thread(),
    };
    let session = desk.at().id();
    desk.sheet(|sheet, _| {
        let attached = &sheet.head().attached;
        assert!(attached.len() == 1 && attached[0].ends_with("images/imagem-2.png"));
        assert!(attached[0].exists());
    });
    let pasted = || Disk::new(&room.0).pasted(place, session).unwrap();
    assert!(pasted().is_empty());
    desk.say(Event::Done);

    desk.click(("answer", 0usize));
    desk.cx.simulate_keystrokes("ctrl-v");
    desk.fresh();
    desk.write("outro");
    assert_eq!(pasted().len(), 1);
    desk.sheet(|sheet, cx| sheet.leave(cx));
    assert_eq!(pasted().len(), 1);

    let mut again = open(&room, cx);
    again.visit(Spot::Session(place.thread, session));
    again.sheet(|sheet, cx| sheet.leave(cx));
    assert_eq!(pasted().len(), 1);
}

#[gpui_kit::test]
fn an_attached_image_opens_in_the_viewer(cx: &mut TestAppContext) {
    let room = Room::new();
    fs::create_dir_all(&room.0).unwrap();
    let paths = ["a.png", "nota.txt", "b.PNG"].map(|name| room.0.join(name));
    paths.iter().for_each(|path| fs::write(path, "").unwrap());
    let mut desk = open(&room, cx);
    let thread = desk.at().thread();
    desk.visit(Spot::Thread(thread));
    let whole = desk.desk.clone();
    whole.update(desk.cx, |desk, cx| desk.attach(thread, paths.to_vec(), cx));
    assert!(!desk.shows(("board", 4usize)));
    desk.click(("board", 3usize));
    assert!(desk.shows("viewer-next"));
    desk.cx.simulate_keystrokes("right");
    desk.cx.simulate_keystrokes("escape");
    assert!(!desk.shows("viewer-next"));
}

#[gpui_kit::test]
fn an_attached_repository_shows_what_changed(cx: &mut TestAppContext) {
    let room = Room::new();
    let folder = room.0.join("loja");
    fs::create_dir_all(&folder).unwrap();
    let mut git = std::process::Command::new("git");
    assert!(
        git.arg("init")
            .arg(&folder)
            .output()
            .unwrap()
            .status
            .success()
    );
    let mut desk = open(&room, cx);
    let thread = desk.at().thread();
    desk.visit(Spot::Thread(thread));
    let whole = desk.desk.clone();
    whole.update(desk.cx, |desk, cx| {
        desk.attach(thread, vec![folder.clone()], cx)
    });
    assert!(!desk.shows("added"));
    fs::write(folder.join("nota.txt"), "").unwrap();
    desk.cx.executor().advance_clock(Duration::from_secs(4));
    desk.cx.run_until_parked();
    assert!(desk.shows("added") && !desk.shows("changed") && !desk.shows("removed"));
}

#[gpui_kit::test]
fn many_images_wait_for_the_scroll_to_show(cx: &mut TestAppContext) {
    let room = Room::new();
    fs::create_dir_all(&room.0).unwrap();
    let paths = (0..12).map(|index| room.0.join(format!("{index}.png")));
    let paths = paths.collect::<Vec<_>>();
    paths.iter().for_each(|path| fs::write(path, "").unwrap());
    let mut desk = open(&room, cx);
    let thread = desk.at().thread();
    desk.visit(Spot::Thread(thread));
    let whole = desk.desk.clone();
    whole.update(desk.cx, |desk, cx| desk.attach(thread, paths, cx));
    let (first, last) = (("board", 2usize), ("board", 13usize));
    assert!(desk.shows(first) && desk.shows(("board", 7usize)));
    assert!(!desk.shows(("board", 8usize)) && !desk.shows(last));
    let title = desk.top("attach");
    let scroll = |desk: &mut Bench, by: f32| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
            window.scroll(("board", 0usize), delta, cx);
        });
        desk.frames(2);
    };
    scroll(&mut desk, -900.);
    assert!(!desk.shows(first) && desk.shows(last));
    assert_eq!(desk.top("attach"), title);
    scroll(&mut desk, 900.);
    assert!(desk.shows(first) && !desk.shows(last));
}

#[gpui_kit::test]
fn an_image_grows_with_the_wheel_and_moves_with_the_mouse(cx: &mut TestAppContext) {
    let room = Room::new();
    fs::create_dir_all(&room.0).unwrap();
    let path = room.0.join("a.svg");
    let drawing = r#"<svg xmlns="http://www.w3.org/2000/svg" width="900" height="700"/>"#;
    fs::write(&path, drawing).unwrap();
    let mut desk = open(&room, cx);
    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.look(vec![path], 0, window, cx));
    });
    for _ in 0..200 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        if desk.shows("picture") {
            break;
        }
    }
    desk.frames(2);
    let view = |desk: &mut Bench| {
        desk.desk.read_with(desk.cx, |desk, cx| {
            desk.viewer.as_ref().unwrap().0.read(cx).view()
        })
    };
    let middle = point(px(650.), px(420.));
    let drag = |desk: &mut Bench| {
        desk.cx
            .simulate_mouse_down(middle, MouseButton::Left, Modifiers::default());
        let to = middle + point(px(60.), px(30.));
        desk.cx
            .simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        desk.cx
            .simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
        desk.frames(1);
    };
    let scroll = |desk: &mut Bench, lines: f32, modifiers| {
        desk.cx.simulate_event(ScrollEvent {
            position: middle,
            delta: ScrollDelta::Lines(point(0., lines)),
            modifiers,
            ..Default::default()
        });
        desk.frames(1);
    };
    drag(&mut desk);
    scroll(&mut desk, 3., Modifiers::default());
    assert_eq!(view(&mut desk), (1., point(px(0.), px(0.))));
    scroll(&mut desk, 15., Modifiers::control());
    let (zoom, before) = view(&mut desk);
    assert!(zoom > 2., "{zoom}");
    drag(&mut desk);
    let moved = view(&mut desk).1 - before;
    assert_eq!(moved.map(|side| side.round()), point(px(60.), px(30.)));
    scroll(&mut desk, -20., Modifiers::control());
    let (zoom, offset) = view(&mut desk);
    assert_eq!(zoom, 1.);
    assert_eq!(offset.map(|side| side.round()), Point::default());
}

#[gpui_kit::test]
fn an_image_the_agent_mentions_shows_in_the_reply_and_in_the_session(cx: &mut TestAppContext) {
    let room = Room::new();
    let folder = room.0.join("mesa");
    fs::create_dir_all(folder.join("arte")).unwrap();
    fs::write(folder.join("arte/capa.png"), "").unwrap();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1600.), px(900.)));
    let own = folder.clone();
    desk.sheet(|sheet, cx| sheet.take(vec![own], cx));
    desk.write("faz a capa");
    desk.say(Event::Text(
        "Salvei em `arte/capa.png`, sem `falta.png`.".into(),
    ));
    desk.say(Event::Done);
    let picture = ("picture", 2usize);
    assert!(desk.shows(picture) && !desk.shows(("picture", 3usize)));
    assert!(desk.shows(("own", 2usize)));
    desk.click(picture);
    assert!(desk.shows("viewer-close"));
}

impl Bench<'_> {
    fn part(&mut self, spot: Spot) -> (Entity<Desk>, VisualTestContext) {
        let desk = self.desk.clone();
        self.cx
            .update(|window, cx| desk.update(cx, |desk, cx| desk.part(spot, window, cx)));
        self.cx.run_until_parked();
        let deck = self.desk.read_with(self.cx, |desk, cx| {
            desk.fleet.read(cx).deck(Scope::of(spot)).unwrap()
        });
        let window = VisualTestContext::from_window(deck.window, self.cx);
        (deck.desk.upgrade().unwrap(), window)
    }

    fn owns(&mut self, session: Uuid) -> bool {
        let me = self.desk.entity_id();
        self.desk
            .read_with(self.cx, |desk, cx| desk.fleet.read(cx).owns(me, session))
    }
}

#[gpui_kit::test]
fn a_session_goes_on_in_its_own_window_and_comes_back(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let session = desk.at();
    let (other, mut window) = desk.part(session);
    assert_eq!(desk.at(), Spot::Thread(session.thread()));
    assert_eq!(other.read_with(&window, |desk, _| desk.at), session);
    desk.say(Event::Text("olá".into()));
    desk.say(Event::Done);
    window.simulate_input("dois");
    window.simulate_keystrokes("ctrl-enter");
    window.executor().advance_clock(Duration::from_secs(1));
    window.run_until_parked();
    assert_eq!(desk.sent(), ["um", "dois"]);
    assert_eq!(desk.fake.0.borrow().briefs.len(), 1);
    desk.click(ElementId::Uuid(session.id()));
    assert!(desk.shows("fetch"));
    assert!(!desk.owns(session.id()));
    assert_eq!(other.read_with(&window, |desk, _| desk.at), session);
    drop(other);
    window.update(|window, _| window.remove_window());
    desk.cx.run_until_parked();
    assert!(desk.owns(session.id()));
    desk.say(Event::Text("de volta".into()));
    desk.say(Event::Done);
    desk.click(ElementId::Uuid(session.id()));
    assert_eq!(desk.turns(), ["um", "olá", "dois", "de volta"]);
    desk.write("três");
    assert_eq!(desk.sent().len(), 3);
}

#[gpui_kit::test]
fn closing_warns_while_a_session_is_working(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    assert!(!desk.cx.simulate_close());
    desk.cx.run_until_parked();
    assert!(desk.shows("ok"));
    desk.click("cancel");
    assert!(!desk.shows("ok"));
    desk.cx.simulate_keystrokes("ctrl-q");
    desk.cx.simulate_keystrokes("ctrl-q");
    desk.cx.run_until_parked();
    assert!(desk.shows("ok"));
    desk.click("cancel");
    assert!(!desk.shows("ok"));
    desk.say(ask());
    assert!(!desk.cx.simulate_close());
    desk.cx.run_until_parked();
    desk.click("cancel");
    desk.click("allow");
    desk.say(errand(News::Began(Kind::Agent, "Comparar bancos".into())));
    desk.say(Event::Done);
    assert!(!desk.cx.simulate_close());
    desk.cx.run_until_parked();
    desk.click("cancel");
    desk.say(errand(News::Ended(End::Stopped)));
    assert!(desk.cx.simulate_close());
    desk.cx.simulate_keystrokes("ctrl-q");
    desk.cx.run_until_parked();
    assert!(!desk.shows("ok"));
}

#[gpui_kit::test]
fn a_warned_window_closes_when_confirmed(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let place = Place {
        profile: desk.profile(),
        thread: desk.at().thread(),
    };
    let (_, mut other) = desk.part(desk.desk.read_with(desk.cx, |desk, _| desk.at));
    assert!(other.simulate_close());
    other.update(|window, _| window.remove_window());
    desk.cx.run_until_parked();
    assert!(!desk.cx.simulate_close());
    desk.cx.run_until_parked();
    let before = desk.cx.windows().len();
    desk.cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("ok", cx);
    });
    desk.cx.run_until_parked();
    assert_eq!(desk.cx.windows().len(), before - 1);
    let saved = Disk::new(&room.0).sessions(place).unwrap().remove(0);
    assert_eq!(saved.left.len(), 1);
}

#[gpui_kit::test]
fn windows_of_the_same_thread_follow_each_other(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Done);
    let thread = Spot::Thread(desk.at().thread());
    desk.visit(thread);
    let (other, mut window) = desk.part(thread);
    window.simulate_keystrokes("ctrl-n");
    window.simulate_input("dois");
    window.simulate_keystrokes("ctrl-enter");
    window.executor().advance_clock(Duration::from_secs(1));
    window.run_until_parked();
    let heads = |desk: &mut Bench| {
        desk.desk.read_with(desk.cx, |desk, _| {
            let shelf = desk.library.shelf(desk.at.thread());
            shelf.map_or(0, |shelf| shelf.heads.len())
        })
    };
    assert_eq!(heads(&mut desk), 2);
    let whole = desk.desk.clone();
    whole.update(desk.cx, |desk, cx| {
        desk.library
            .edit(thread.thread(), |thread| thread.name = "Loja".into());
        cx.notify();
    });
    desk.cx.run_until_parked();
    let label = other.read_with(&window, |desk, _| desk.label(thread));
    assert_eq!(label, "Loja");
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.discard(thread, window, cx));
    });
    desk.cx.run_until_parked();
    assert_eq!(desk.cx.windows().len(), 1);
}

#[gpui_kit::test]
fn a_session_is_brought_back_from_its_window(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let session = desk.at();
    let (other, _) = desk.part(session);
    drop(other);
    desk.click(ElementId::Uuid(session.id()));
    desk.click("fetch");
    assert!(desk.owns(session.id()));
    assert_eq!(desk.at(), session);
    assert_eq!(desk.cx.windows().len(), 1);
    desk.say(Event::Text("olá".into()));
    desk.say(Event::Done);
    desk.write("dois");
    assert_eq!(desk.turns(), ["um", "olá", "dois"]);
}

#[gpui_kit::test]
fn a_wide_window_lists_the_topics_beside_the_chosen_one(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1800.), px(900.)));
    desk.cx.run_until_parked();
    desk.write("um");
    desk.say(Event::Done);
    desk.write("dois");
    desk.say(Event::Done);
    assert!(desk.shows(("entry", 1usize)) && !desk.shows(("entry", 0usize)));
    assert!(!desk.shows("rail"));
    desk.click(("index", 1usize));
    assert!(desk.shows(("entry", 0usize)) && !desk.shows(("entry", 1usize)));
    desk.write("três");
    assert!(desk.shows(("entry", 2usize)) && !desk.shows(("entry", 0usize)));
    desk.cx.simulate_resize(size(px(1300.), px(900.)));
    desk.cx.run_until_parked();
    assert!(!desk.shows(("index", 0usize)) && desk.shows("rail"));
}

#[gpui_kit::test]
fn the_sidebar_folds_and_comes_back(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    assert!(desk.shows("new-thread"));
    desk.click("fold-sidebar");
    assert!(!desk.shows("new-thread"));
    desk.cx.simulate_keystrokes("ctrl-b");
    assert!(desk.shows("new-thread"));
}

#[gpui_kit::test]
fn requests_of_every_session_wait_in_line_in_the_sidebar(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let request = |id: &str| {
        Event::Ask(Ask {
            id: id.into(),
            step: Step::Run("Listar".into()),
            detail: format!("ls {id}"),
        })
    };
    desk.write("um");
    desk.say(errand(News::Began(Kind::Agent, "Olhar".into())));
    desk.say(request("a1"));
    desk.say(request("a2"));
    desk.cx.simulate_keystrokes("ctrl-n");
    desk.write("dois");
    desk.say(request("b1"));
    let line = |desk: &mut Bench| {
        desk.desk.read_with(desk.cx, |desk, cx| {
            let requests = desk.requests(cx).into_iter();
            requests
                .map(|(_, request)| request.ask.id)
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(line(&mut desk), ["a1", "a2", "b1"]);
    let second = desk.at();
    desk.click("request-allow");
    assert_eq!(line(&mut desk), ["a2", "b1"]);
    desk.click("request-deny");
    assert_eq!(line(&mut desk), ["b1"]);
    assert_eq!(desk.at(), second);
    let answers = desk.fake.0.borrow().answers.clone();
    assert_eq!(answers, [("a1".to_owned(), true), ("a2".to_owned(), false)]);
}

#[gpui_kit::test]
fn a_growing_answer_stays_in_sight(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(9)));
    desk.say(Event::Done);
    desk.click(("answer", 0usize));
    for _ in 0..8 {
        desk.cx.simulate_input("texto");
        desk.cx.simulate_keystrokes("enter");
        desk.frames(2);
    }
    let bottom = desk.cx.update(|window, cx| {
        window.render_frame(cx);
        window.find(("answer", 0usize)).bounds().bottom()
    });
    assert!(bottom <= desk.top("agent-button"), "{bottom:?}");
    assert!(bottom > px(700.), "{bottom:?}");
}

#[gpui_kit::test]
fn an_attachment_leaves_only_after_you_confirm(cx: &mut TestAppContext) {
    let room = Room::new();
    fs::create_dir_all(room.0.join("mesa")).unwrap();
    fs::write(room.0.join("a.png"), "").unwrap();
    let mut desk = open(&room, cx);
    let thread = desk.at().thread();
    desk.visit(Spot::Thread(thread));
    let paths = ["mesa", "a.png"].map(|name| room.0.join(name));
    let whole = desk.desk.clone();
    whole.update(desk.cx, |desk, cx| desk.attach(thread, paths.to_vec(), cx));
    let left = |desk: &mut Bench| {
        desk.desk.read_with(desk.cx, |desk, _| {
            desk.library.shelf(thread).unwrap().thread.attached.len()
        })
    };
    for (path, choice, count) in [
        (&paths[1], "cancel", 2),
        (&paths[1], "ok", 1),
        (&paths[0], "ok", 0),
    ] {
        let row = ElementId::Name(format!("board:{}", path.display()).into());
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.hover(row, cx);
        });
        desk.click(ElementId::Name(
            format!("remove-board:{}", path.display()).into(),
        ));
        assert!(!desk.shows("viewer-close"));
        desk.click(choice);
        assert_eq!(left(&mut desk), count);
    }
    assert!(paths[1].exists());
}

#[gpui_kit::test]
fn the_session_margin_removes_what_was_cited_and_what_is_shared(cx: &mut TestAppContext) {
    let room = Room::new();
    let folder = room.0.join("mesa");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("capa.png"), "").unwrap();
    let mut desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1800.), px(900.)));
    desk.cx.run_until_parked();
    let thread = desk.at().thread();
    let (whole, shared) = (desk.desk.clone(), folder.clone());
    whole.update(desk.cx, |desk, cx| desk.attach(thread, vec![shared], cx));
    desk.write("faz a capa");
    desk.say(Event::Text("Salvei em `capa.png`.".into()));
    desk.say(Event::Done);
    let mut remove = |scope: &str, path: PathBuf| {
        let id = format!("{scope}:{}", path.display());
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.hover(ElementId::Name(id.clone().into()), cx);
        });
        desk.click(ElementId::Name(format!("remove-{id}").into()));
        desk.click("ok");
        desk.shows(ElementId::Name(id.into()))
    };
    assert!(!remove("own", folder.join("capa.png")));
    assert!(!remove("shared", folder.clone()));
    assert!(desk.shows(("picture", 2usize)));
    let left = desk.desk.read_with(desk.cx, |desk, _| {
        desk.library.shelf(thread).unwrap().thread.attached.len()
    });
    assert_eq!(left, 0);
}

#[gpui_kit::test]
fn the_page_follows_the_reply_until_you_scroll_up(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let pour = |desk: &mut Bench| {
        for _ in 0..12 {
            desk.say(Event::Text("linha\n\n".repeat(3)));
            desk.frames(2);
        }
    };
    pour(&mut desk);
    let stop = desk.top("stop");
    assert!(
        stop > px(500.) && stop < desk.top("agent-button"),
        "{stop:?}"
    );
    desk.roll(300.);
    let before = desk.top(("entry", 1usize));
    pour(&mut desk);
    assert_eq!(desk.top(("entry", 1usize)), before);
    desk.roll(-9000.);
    pour(&mut desk);
    let stop = desk.top("stop");
    assert!(
        stop > px(500.) && stop < desk.top("agent-button"),
        "{stop:?}"
    );
    desk.say(Event::Done);
    desk.frames(2);
    assert!(desk.top(("answer", 0usize)) < desk.top("agent-button"));
}

#[gpui_kit::test]
fn the_page_keeps_following_when_the_content_shrinks(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(40)));
    desk.say(Event::Done);
    desk.frames(3);
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.cx.simulate_keystrokes("enter enter enter");
    desk.send();
    desk.frames(3);
    desk.cx.simulate_input("três\n\n\n\n");
    desk.frames(3);
    for _ in 0..8 {
        desk.cx.simulate_keystrokes("backspace");
        desk.frames(1);
    }
    for _ in 0..12 {
        desk.say(Event::Step(Step::Read("nota.txt".into())));
        desk.say(Event::Text("linha\n\n".repeat(3)));
        desk.frames(2);
    }
    let stop = desk.top("stop");
    assert!(
        stop > px(500.) && stop < desk.top("agent-button"),
        "{stop:?}"
    );
}

#[gpui_kit::test]
fn a_link_is_copied_from_its_menu(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text(
        "[Documentação](https://docs.rs/gpui)\n\nfim".into(),
    ));
    desk.say(Event::Done);
    desk.frames(3);
    let menu = |desk: &mut Bench, down: f32| {
        let entry = desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(("entry", 1usize)).bounds()
        });
        let at = point(entry.left() + px(20.), entry.bottom() - px(down));
        let (button, keys) = (MouseButton::Right, Modifiers::default());
        desk.cx.simulate_mouse_move(at, None, keys);
        desk.frames(2);
        desk.cx.simulate_mouse_down(at, button, keys);
        desk.cx.simulate_mouse_up(at, button, keys);
        desk.cx.simulate_keystrokes("down enter");
        desk.cx.run_until_parked();
        let copied = desk.cx.read_from_clipboard();
        copied.and_then(|item| item.text()).unwrap_or_default()
    };
    assert_eq!(menu(&mut desk, 52.), "https://docs.rs/gpui");
    assert!(menu(&mut desk, 12.).contains("fim"));
}

#[gpui_kit::test]
fn a_session_and_a_thread_leave_only_after_you_confirm(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let session = desk.at();
    let thread = Spot::Thread(session.thread());
    let whole = desk.desk.clone();
    let remove = |desk: &mut Bench, spot: Spot, choice: &'static str| {
        desk.cx
            .update(|window, cx| whole.update(cx, |desk, cx| desk.remove(spot, window, cx)));
        desk.cx.run_until_parked();
        desk.click(choice);
        desk.desk.read_with(desk.cx, |desk, _| {
            let shelf = desk.library.shelf(spot.thread());
            shelf.map(|shelf| shelf.heads.len())
        })
    };
    assert_eq!(remove(&mut desk, session, "cancel"), Some(1));
    assert_eq!(remove(&mut desk, session, "ok"), Some(0));
    assert_eq!(remove(&mut desk, thread, "cancel"), Some(0));
    assert_eq!(remove(&mut desk, thread, "ok"), None);
}

#[gpui_kit::test]
fn a_profile_may_have_no_threads(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let thread = Spot::Thread(desk.at().thread());
    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.discard(thread, window, cx));
    });
    assert_eq!((desk.at(), desk.names().len()), (Spot::Nowhere, 0));
    desk.click("first-thread");
    assert_eq!(desk.names(), ["Sem título"]);
    assert!(desk.shows("send"));
}

#[gpui_kit::test]
fn the_text_grows_and_shrinks_and_stays_so_next_time(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let tall = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find("new-thread").bounds().size.height
        })
    };
    let plain = tall(&mut desk);
    let near = |tall: Pixels, scale: f32| (tall - plain * scale).abs() < px(1.);
    desk.cx.simulate_keystrokes("ctrl-+ ctrl-+");
    assert!(near(tall(&mut desk), 1.2));
    assert_eq!(Disk::new(&room.0).zoom(), Some(120));
    desk.cx.simulate_keystrokes("ctrl-_ ctrl-_ ctrl-_");
    assert!(near(tall(&mut desk), 0.9));
    desk.cx.simulate_keystrokes(&["ctrl-_"; 9].join(" "));
    assert_eq!(Disk::new(&room.0).zoom(), Some(70));

    cx.update(|cx| theme::resize(100, cx));
    let mut again = open(&room, cx);
    assert!(near(tall(&mut again), 0.7));
}

#[gpui_kit::test]
fn the_tone_changes_at_once_and_stays_so_next_time(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let light = theme::palette().paper;
    desk.cx.simulate_keystrokes("ctrl-+");
    desk.click("persona");
    desk.click("edit-profile");
    let form = desk
        .desk
        .read_with(desk.cx, |desk, _| match &desk.page.as_ref().unwrap().0 {
            Page::Form(form) => form.clone(),
            Page::Picker(_) => unreachable!(),
        });
    form.update(desk.cx, |_, cx| cx.emit(Verdict::Tone(Tone::Dark)));
    form.update(desk.cx, |_, cx| cx.emit(Verdict::Glass(30)));
    desk.cx.run_until_parked();
    assert_ne!(theme::palette().paper, light);
    assert!(desk.shows("save"));
    assert_eq!(desk.cx.update(|_, cx| theme::zoom(cx)), 110);
    assert_eq!(Disk::new(&room.0).tone(), Tone::Dark);
    assert_eq!(Disk::new(&room.0).glass(), Some(30));

    cx.update(|cx| {
        theme::dress(Tone::Light, cx);
        theme::glaze(0, cx);
    });
    open(&room, cx);
    assert_ne!(theme::palette().paper, light);
    assert_eq!(cx.update(|cx| theme::glass(cx)), 30);
}

#[gpui_kit::test]
fn an_image_shows_before_it_is_sent(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let image = Image::from_bytes(ImageFormat::Png, b"png".to_vec());
    desk.cx.write_to_clipboard(ClipboardItem::new_image(&image));
    desk.cx.simulate_keystrokes("ctrl-v");
    let draft = ("draft-picture", 2usize);
    assert!(desk.shows(draft));
    desk.click(draft);
    assert!(desk.shows("viewer-close"));
    desk.cx.simulate_keystrokes("escape");
    assert!(!desk.shows("viewer-close"));
    desk.write("veja");
    assert_eq!(desk.turns(), ["imagem-1.png veja"]);
    assert!(!desk.shows(draft) && desk.shows(("picture", 2usize)));

    desk.click(("answer", 0usize));
    desk.cx.simulate_input("imagem-1.png");
    assert!(desk.shows(("answer-picture", 2usize)));
    desk.send();
    assert!(!desk.shows(("answer-picture", 2usize)));
    assert!(desk.shows(("queued", 2usize)));
}

#[gpui_kit::test]
fn a_request_cut_by_closing_the_app_waits_in_its_topic(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Step(Step::Read("nota.txt".into())));
    desk.write("na fila");
    let (spot, place) = (
        desk.at(),
        Place {
            profile: desk.profile(),
            thread: desk.at().thread(),
        },
    );
    let saved = Disk::new(&room.0).sessions(place).unwrap().remove(0);
    assert_eq!((saved.queue.len(), saved.left.len()), (1, 1));
    desk.sheet(|sheet, cx| sheet.leave(cx));

    let mut again = open(&room, cx);
    let whole = again.desk.clone();
    again
        .cx
        .update(|window, cx| whole.update(cx, |desk, cx| desk.go(spot, window, cx)));
    let list = again.list();
    let facts = list.iter().map(|(_, fact, held)| (fact.as_str(), *held));
    assert_eq!(
        facts.collect::<Vec<_>>(),
        [("pendente", true), ("interrompido", true)]
    );
    assert!(again.shows("retake") && !again.shows("resume"));
    again.click("retake");
    assert!(!again.shows("retake"));
    let sent = again.sent();
    assert!(sent[0].ends_with("Continue de onde parou."), "{sent:?}");
    again.say(Event::Text("pronto".into()));
    again.say(Event::Done);
    assert_eq!(
        again.turns()[..3],
        ["um", "Continue de onde parou.", "pronto"]
    );
    let saved = Disk::new(&room.0).sessions(place).unwrap().remove(0);
    assert!(saved.queue.is_empty());
    assert_eq!(saved.left.len(), 1);
    again.say(Event::Done);
    let saved = Disk::new(&room.0).sessions(place).unwrap().remove(0);
    assert!(saved.left.is_empty());
}

impl Bench<'_> {
    fn call(&mut self, folder: Option<&PathBuf>) {
        let fleet = self.desk.read_with(self.cx, |desk, _| desk.fleet.clone());
        let folder = folder.cloned();
        self.cx.update(|_, cx| {
            cx.defer(move |cx| Desk::receive(&fleet, folder, cx));
        });
        self.cx.run_until_parked();
    }
}

#[gpui_kit::test]
fn a_second_about_opens_its_folder_in_this_window(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let before = desk.at();
    let folder = room.0.join("mesa");
    desk.call(None);
    assert_eq!(desk.at(), before);
    desk.call(Some(&folder));
    let fresh = desk.at();
    assert!(matches!(fresh, Spot::Session(..)) && fresh.thread() != before.thread());
    desk.say(Event::Text("sigo aqui".into()));
    desk.write("dois");
    desk.visit(before);
    desk.call(Some(&folder));
    assert_eq!(desk.at(), Spot::Thread(fresh.thread()));
    assert_eq!(desk.cx.windows().len(), 1);
    desk.visit(before);
    assert_eq!(desk.turns().last().unwrap(), "sigo aqui");
}

#[gpui_kit::test]
fn a_second_about_reopens_the_whole_window(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Done);
    let spot = desk.at();
    let (other, mut window) = desk.part(spot);
    let fleet = desk.desk.read_with(desk.cx, |desk, _| desk.fleet.clone());
    desk.cx.update(|window, _| window.remove_window());
    drop(desk);
    window.run_until_parked();
    assert_eq!(window.windows().len(), 1);
    let folder = room.0.join("mesa");
    window.update(|_, cx| {
        let fleet = fleet.clone();
        cx.defer(move |cx| Desk::receive(&fleet, Some(folder), cx));
    });
    window.run_until_parked();
    assert_eq!(window.windows().len(), 2);
    let whole = fleet.read_with(&window, |fleet, _| fleet.deck(Scope::Whole));
    let whole = whole.unwrap().desk.upgrade().unwrap();
    let thread = whole.read_with(&window, |desk, _| desk.at.thread());
    let named = whole.read_with(&window, |desk, _| {
        desk.library
            .shelf(thread)
            .map(|shelf| shelf.thread.name.clone())
    });
    assert_eq!(named.as_deref(), Some("mesa"));
    drop(other);
}

impl Bench<'_> {
    fn post(&mut self, to: Target, text: &str, fresh: bool) -> Receiver<Echo> {
        self.post_with(to, text, fresh, None)
    }

    fn post_with(
        &mut self,
        to: Target,
        text: &str,
        fresh: bool,
        model: Option<&str>,
    ) -> Receiver<Echo> {
        let fleet = self.desk.read_with(self.cx, |desk, _| desk.fleet.clone());
        let (sender, echoes) = channel();
        let post = Post {
            to,
            text: text.to_owned(),
            agent: None,
            model: model.map(str::to_owned),
            fresh,
            wait: true,
        };
        let reply = Box::new(move |echo| {
            sender.send(echo).ok();
        });
        self.cx.update(|_, cx| {
            cx.defer(move |cx| Desk::accept(&fleet, Visit::Post(post, reply), cx));
        });
        self.cx.run_until_parked();
        echoes
    }

    fn place(&mut self) -> Place {
        let thread = self.at().thread();
        self.desk
            .read_with(self.cx, |desk, _| desk.library.place(thread))
    }
}

#[gpui_kit::test]
fn a_message_from_outside_goes_on_with_the_last_topic(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Done);
    desk.cx.simulate_input("rascunho");
    let (at, place, draft) = (desk.at(), desk.place(), desk.draft());
    let to = Target::Session(place, at.id());
    let echoes = desk.post(to.clone(), "dois", false);
    assert_eq!(echoes.try_recv(), Ok(Echo::Sent(place, at.id())));
    assert_eq!(desk.sent(), ["um", "dois"]);
    assert_eq!(desk.list().len(), 1);
    desk.say(ask());
    assert_eq!(echoes.try_recv(), Ok(Echo::Asking));
    desk.say(Event::Text("pronto".into()));
    assert!(echoes.try_recv().is_err());
    desk.click("allow");
    desk.say(Event::Done);
    assert_eq!(echoes.try_recv(), Ok(Echo::Answer("pronto".into())));

    let echoes = desk.post(to, "três", true);
    assert_eq!(desk.list().len(), 2);
    desk.say(Event::Failed("sem crédito".into()));
    let last = echoes.try_iter().last();
    assert_eq!(last, Some(Echo::Lost("sem crédito".into())));
    assert_eq!((desk.at(), desk.draft()), (at, draft));
}

#[gpui_kit::test]
fn a_message_to_a_thread_opens_a_session_without_taking_the_window(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let (at, place) = (desk.at(), desk.place());
    let echoes = desk.post(Target::Thread(place), "dois", false);
    let Ok(Echo::Sent(_, fresh)) = echoes.try_recv() else {
        panic!("the message was not sent");
    };
    assert_ne!(fresh, at.id());
    assert_eq!(desk.at(), at);
    assert_eq!(Disk::new(&room.0).sessions(place).unwrap().len(), 2);

    let gone = Target::Session(place, Uuid::now_v7());
    let echoes = desk.post(gone, "três", false);
    assert!(matches!(echoes.try_recv(), Ok(Echo::Lost(_))));
}

#[gpui_kit::test]
fn a_text_from_a_terminal_reuses_its_thread_even_renamed(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let before = desk.at();
    let caller = Target::Caller("kitty".into());
    desk.post(caller.clone(), "Olá mundo", false);
    let first = desk.at();
    assert_ne!(first.thread(), before.thread());
    assert_eq!(desk.turns(), ["Olá mundo"]);
    assert_eq!(desk.fake.0.borrow().briefs[1].folder, PathBuf::from("/"));
    desk.desk.update(desk.cx, |desk, _| {
        let thread = first.thread();
        desk.library
            .edit(thread, |thread| thread.name = "Rápidas".into());
    });
    desk.post(caller, "de novo", false);
    assert_eq!(desk.at().thread(), first.thread());
    assert_ne!(desk.at(), first);
    assert!(desk.names().contains(&"Rápidas".to_owned()));
}

#[gpui_kit::test]
fn a_message_reaches_a_thread_of_another_profile(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Done);
    let (spot, place) = (desk.at(), desk.place());
    let other = Profile::new("Outro", 1);
    desk.desk.update(desk.cx, |desk, _| {
        desk.library.save_profile(&other);
    });
    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.become_profile(other.id, window, cx));
    });
    let echoes = desk.post(Target::Session(place, spot.id()), "dois", false);
    assert_eq!(echoes.try_recv(), Ok(Echo::Sent(place, spot.id())));
    let echoes = desk.post(Target::Thread(place), "três", false);
    assert!(matches!(echoes.try_recv(), Ok(Echo::Sent(..))));
    assert_eq!(desk.profile(), other.id);
    let disk = Disk::new(&room.0);
    assert_eq!(disk.sessions(place).unwrap().len(), 2);
    assert_eq!(disk.turns(place, spot.id()).unwrap().len(), 2);
}

#[gpui_kit::test]
fn a_message_uses_the_model_asked_or_the_one_of_the_profile(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.desk.update(desk.cx, |desk, _| {
        let mut profile = desk.library.profile.clone();
        let tuning = desk.desktop.crew.fit(None);
        profile.tuning = Some(Tuning {
            model: "two".into(),
            ..tuning
        });
        desk.library.save_profile(&profile);
    });
    let caller = || Target::Caller("kitty".into());
    let models = |desk: &Bench| {
        let log = desk.fake.0.borrow();
        let briefs = log.briefs.iter();
        briefs
            .map(|brief| brief.tuning.model.clone())
            .collect::<Vec<_>>()
    };
    desk.post(caller(), "um", false);
    assert_eq!(models(&desk), ["two"]);
    desk.post_with(caller(), "dois", false, Some("one"));
    assert_eq!(models(&desk), ["two", "one"]);

    desk.say(Event::Done);
    let to = Target::Session(desk.place(), desk.at().id());
    desk.post(to.clone(), "três", false);
    assert_eq!(models(&desk), ["two", "one"]);
    desk.say(Event::Done);
    desk.post_with(to, "quatro", false, Some("two"));
    assert_eq!(models(&desk), ["two", "one", "two"]);

    let count = desk.names().len();
    let echoes = desk.post_with(Target::Caller("outro".into()), "cinco", false, Some("x"));
    assert!(matches!(echoes.try_recv(), Ok(Echo::Lost(_))));
    assert_eq!(desk.names().len(), count);
}

#[gpui_kit::test]
fn another_agent_takes_over_knowing_what_was_said(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("resposta".into()));
    desk.say(Event::Done);
    let (place, session) = (desk.place(), desk.at().id());
    let agent = |desk: &Bench| {
        let briefs = desk.fake.0.borrow().briefs.clone();
        let last = briefs.last().unwrap();
        (briefs.len(), last.tuning.agent.clone(), last.start.clone())
    };
    assert_eq!(agent(&desk), (1, "fake".into(), Start::New));

    desk.click("agent-button");
    desk.click("other");
    desk.click("fake");
    desk.cx.simulate_keystrokes("escape");
    desk.post(Target::Session(place, session), "dois", false);
    assert_eq!(agent(&desk).0, 1);
    desk.say(Event::Done);

    desk.click("agent-button");
    desk.click("other");
    desk.cx.simulate_keystrokes("escape");
    desk.post(Target::Session(place, session), "três", false);
    assert_eq!(agent(&desk), (2, "other".into(), Start::New));
    let sent = desk.sent().pop().unwrap();
    assert!(
        sent.contains("resposta") && sent.ends_with("três"),
        "{sent}"
    );
    desk.say(Event::Text("sou outro".into()));
    desk.say(Event::Done);

    let disk = Disk::new(&room.0);
    let turns = disk.turns(place, session).unwrap().into_iter();
    let voices = turns.filter_map(|turn| turn.agent).collect::<Vec<_>>();
    assert_eq!(voices, ["fake", "other"]);
    let link = disk.sessions(place).unwrap().remove(0).link.unwrap();
    assert_eq!(link.agent, "other");
    desk.post(Target::Session(place, session), "quatro", false);
    assert_eq!(desk.sent().pop().unwrap(), "quatro");
}

#[gpui_kit::test]
fn the_profile_chooses_the_agent_of_new_sessions(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let whole = desk.desk.clone();
    desk.cx.update(|window, cx| {
        whole.update(cx, |desk, cx| desk.edit_profile(window, cx));
    });
    desk.click("other");
    desk.click("save");
    let saved = Disk::new(&room.0).profiles().unwrap().remove(0);
    assert_eq!(saved.tuning.unwrap().agent, "other");
    desk.post(Target::Caller("kitty".into()), "dois", false);
    let briefs = desk.fake.0.borrow().briefs.clone();
    assert_eq!(briefs.last().unwrap().tuning.agent, "other");
}

fn whole(from: &str) -> Start {
    Start::Fork {
        from: from.into(),
        mark: None,
    }
}

fn picking(desk: &mut Bench) {
    let thread = desk.at().thread();
    let view = desk.desk.clone();
    desk.cx.update(|window, cx| {
        view.update(cx, |desk, cx| desk.go(Spot::Thread(thread), window, cx));
    });
    desk.click("import");
}

#[gpui_kit::test]
fn an_imported_conversation_goes_on_as_a_copy(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    picking(&mut desk);
    desk.click(("past", 1usize));
    desk.click("take");
    assert!(matches!(desk.at(), Spot::Session(..)));
    assert_eq!(desk.turns(), ["pergunta cha", "resposta cha"]);
    assert_eq!(titles(&room), ["Chá gelado"]);

    desk.write("e agora?");
    {
        let log = desk.fake.0.borrow();
        assert_eq!(log.briefs[0].start, whole("cha"));
        assert_ne!(log.briefs[0].session, "cha");
        assert!(log.sent[0].contains("/srv/cha") && !log.sent[0].contains("pergunta"));
    }
    desk.say(Event::Woke);
    desk.say(Event::Done);
    let own = desk.fake.0.borrow().briefs[0].session.clone();
    desk.sheet(|sheet, _| {
        let head = sheet.head();
        assert_eq!(head.link.as_ref().unwrap().id, own);
        assert_eq!(head.attached, [PathBuf::from("/srv/cha")]);
    });
}

#[gpui_kit::test]
fn several_conversations_come_at_once_and_leave_the_list(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let thread = desk.at().thread();
    desk.desk.clone().update(desk.cx, |desk, cx| {
        desk.attach(thread, vec!["/srv/cafe".into()], cx)
    });
    picking(&mut desk);
    desk.click(("past", 1usize));
    desk.click(("past", 2usize));
    desk.click("take");
    assert_eq!(desk.at(), Spot::Thread(thread));
    assert_eq!(titles(&room), ["Escolha do grão", "Água do filtro"]);

    desk.click("import");
    assert!(desk.shows(("past", 2usize)) && !desk.shows(("past", 3usize)));
    desk.cx.simulate_input("sumi");
    assert!(desk.shows(("past", 1usize)) && !desk.shows(("past", 2usize)));
    desk.click(("past", 1usize));
    desk.click("take");
    assert_eq!(titles(&room).len(), 2);
    let loss = desk
        .desk
        .read_with(desk.cx, |desk, _| desk.library.loss.clone());
    assert!(loss.unwrap().contains("sumiu"));
}

#[gpui_kit::test]
fn an_imported_conversation_that_is_gone_or_changes_agent_is_told_again(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    picking(&mut desk);
    desk.click(("past", 1usize));
    desk.click("take");
    desk.write("e agora?");
    desk.say(Event::Lost);
    {
        let log = desk.fake.0.borrow();
        assert_eq!(log.briefs[1].start, Start::New);
        assert!(log.sent[1].contains("pergunta cha") && log.sent[1].contains("e agora?"));
    }
    desk.say(Event::Done);

    picking(&mut desk);
    desk.click(("past", 1usize));
    desk.click("take");
    desk.sheet(|sheet, cx| {
        let tuning = Tuning {
            agent: "other".into(),
            ..sheet.tuning().clone()
        };
        sheet.tune(tuning, cx);
    });
    desk.write("segue");
    let log = desk.fake.0.borrow();
    assert_eq!(log.briefs.last().unwrap().start, Start::New);
    assert!(log.sent.last().unwrap().contains("pergunta"));
}

fn flag(desk: &mut Bench) -> Flag {
    desk.desk
        .read_with(desk.cx, |desk, cx| desk.fleet.read(cx).flag())
}

fn focus(desk: &mut Bench) {
    desk.cx.update(|window, _| window.activate_window());
    desk.cx.run_until_parked();
}

#[gpui_kit::test]
fn the_taskbar_follows_work_and_requests(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    focus(&mut desk);
    assert_eq!(flag(&mut desk), Flag::default());
    desk.write("um");
    desk.say(Event::Text("olá".into()));
    assert_eq!(flag(&mut desk).bar, Bar::Working);
    desk.say(ask());
    assert_eq!(flag(&mut desk).seal, Seal::Asks(1));
    let kept = desk.desk.read_with(desk.cx, |desk, _| desk.flag);
    assert_eq!(kept.seal, Seal::Asks(1));
    desk.click("allow");
    assert_eq!(flag(&mut desk).seal, Seal::Bare);
    assert_eq!(flag(&mut desk).bar, Bar::Working);
    desk.say(Event::Done);
    assert_eq!(flag(&mut desk), Flag::default());
}

#[gpui_kit::test]
fn the_taskbar_tells_an_answer_that_came_while_away(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    focus(&mut desk);
    desk.write("um");
    desk.cx.deactivate_window();
    desk.say(Event::Text("olá".into()));
    desk.say(Event::Done);
    assert_eq!(flag(&mut desk).seal, Seal::Fresh);
    focus(&mut desk);
    assert_eq!(flag(&mut desk), Flag::default());
}

#[gpui_kit::test]
fn the_taskbar_keeps_the_work_when_its_window_closes(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("olá".into()));
    let session = desk.at();
    let (other, mut window) = desk.part(session);
    drop(other);
    window.update(|window, _| window.remove_window());
    desk.cx.run_until_parked();
    assert!(desk.owns(session.id()));
    assert_eq!(flag(&mut desk).bar, Bar::Working);
}

impl Bench<'_> {
    fn press(&mut self, key: &'static str) {
        let keystroke = Keystroke::parse(key).unwrap();
        self.cx.simulate_keystrokes(key);
        self.cx.simulate_event(KeyUpEvent { keystroke });
        self.frames(2);
    }

    fn answers(&self) -> Vec<(String, bool)> {
        self.fake.0.borrow().answers.clone()
    }
}

#[gpui_kit::test]
fn enter_allows_the_request_in_sight(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("leia");
    desk.say(ask());
    desk.frames(2);
    desk.press("enter");
    assert_eq!(desk.answers(), [("a1".to_owned(), true)]);
    desk.press("enter");
    assert_eq!(desk.answers().len(), 1);

    desk.say(ask());
    desk.click("deny");
    desk.say(ask());
    desk.frames(2);
    desk.press("enter");
    assert_eq!(desk.answers().len(), 3);
    assert!(desk.answers()[2].1);
}

#[gpui_kit::test]
fn enter_held_down_allows_only_one_request(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("leia");
    desk.say(ask());
    desk.say(ask());
    desk.frames(2);
    for _ in 0..3 {
        desk.cx.simulate_keystrokes("enter");
        desk.frames(2);
    }
    assert_eq!(desk.answers().len(), 1);
    desk.press("enter");
    desk.press("enter");
    assert_eq!(desk.answers().len(), 2);
}

#[gpui_kit::test]
fn enter_in_a_field_allows_only_while_it_is_empty(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("leia");
    desk.say(ask());
    desk.frames(2);
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("espera");
    desk.press("enter");
    assert!(desk.answers().is_empty());
    desk.cx.simulate_keystrokes("ctrl-a backspace");
    desk.frames(2);
    desk.press("enter");
    assert_eq!(desk.answers(), [("a1".to_owned(), true)]);
}

#[gpui_kit::test]
fn enter_leaves_a_request_out_of_sight_alone(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(90)));
    desk.say(ask());
    desk.frames(3);
    desk.roll(9000.);
    desk.press("enter");
    assert!(desk.answers().is_empty());
    desk.roll(-9000.);
    desk.roll(300.);
    desk.press("enter");
    assert_eq!(desk.answers().len(), 1);

    desk.say(Event::Done);
    desk.write("dois");
    desk.say(ask());
    desk.pick(1);
    desk.press("enter");
    assert_eq!(desk.answers().len(), 1);
}

#[gpui_kit::test]
fn enter_allows_what_a_background_agent_asks(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(errand(News::Began(Kind::Agent, "Olhar".into())));
    desk.say(Event::Done);
    for id in ["a1", "a2"] {
        desk.say(errand(News::Ask(Ask {
            id: id.into(),
            step: Step::Run("Listar".into()),
            detail: "ls".into(),
        })));
    }
    desk.frames(2);
    desk.press("enter");
    desk.press("enter");
    let allowed = ["a1", "a2"].map(|id| (id.to_owned(), true));
    assert_eq!(desk.answers(), allowed);
}

#[gpui_kit::test]
fn the_arrows_scroll_the_page(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let pour = |desk: &mut Bench| {
        for _ in 0..12 {
            desk.say(Event::Text("linha\n\n".repeat(3)));
            desk.frames(2);
        }
    };
    pour(&mut desk);
    let entry = ("entry", 1usize);
    let start = desk.top(entry);
    desk.press("up");
    desk.press("up");
    let above = desk.top(entry);
    assert!(above > start, "{above:?} {start:?}");
    pour(&mut desk);
    assert_eq!(desk.top(entry), above);
    desk.press("down");
    assert!(desk.top(entry) < above);

    for _ in 0..80 {
        desk.press("down");
    }
    let end = desk.top(entry);
    desk.press("up");
    assert!(desk.top(entry) > end);
}

#[gpui_kit::test]
fn the_arrows_move_the_cursor_once_there_is_text(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Done);
    desk.frames(3);
    desk.click(("answer", 0usize));
    let entry = ("entry", 1usize);
    let start = desk.top(entry);
    desk.press("up");
    let above = desk.top(entry);
    assert!(above > start);
    desk.press("down");
    desk.cx.simulate_input("a\nb");
    desk.frames(3);
    let still = desk.top(entry);
    desk.press("up");
    assert_eq!(desk.top(entry), still);
}

#[gpui_kit::test]
fn enter_on_the_deny_button_denies(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("leia");
    desk.say(ask());
    desk.frames(2);
    let focused = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find("deny").focused() == Some(true)
        })
    };
    let reached = (0..40).any(|_| {
        desk.press("tab");
        focused(&mut desk)
    });
    assert!(reached);
    desk.press("enter");
    assert_eq!(desk.answers(), [("a1".to_owned(), false)]);
}

#[gpui_kit::test]
fn the_arrows_glide_and_stay_where_they_stop(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    let pour = |desk: &mut Bench| {
        for _ in 0..12 {
            desk.say(Event::Text("linha\n\n".repeat(3)));
            desk.frames(2);
        }
    };
    pour(&mut desk);
    desk.cx.update(|_, cx| cx.set_reduce_motion(false));
    let wait = |desk: &mut Bench, frames: usize| {
        for _ in 0..frames {
            desk.cx.executor().advance_clock(Duration::from_millis(16));
            desk.frames(1);
        }
    };
    wait(&mut desk, 60);
    let entry = ("entry", 1usize);
    let start = desk.top(entry);
    desk.cx.simulate_keystrokes("up");
    wait(&mut desk, 2);
    let early = desk.top(entry);
    assert!(
        early > start && early < start + px(40.),
        "{start:?} {early:?}"
    );
    wait(&mut desk, 60);
    let end = desk.top(entry);
    assert!((end - start - px(60.)).abs() < px(1.), "{start:?} {end:?}");
    pour(&mut desk);
    wait(&mut desk, 30);
    assert_eq!(desk.top(entry), end);
}

#[gpui_kit::test]
fn the_wheel_glides_and_the_touchpad_does_not(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Done);
    desk.frames(4);
    desk.cx.update(|_, cx| cx.set_reduce_motion(false));
    let wait = |desk: &mut Bench, frames: usize| {
        for _ in 0..frames {
            desk.cx.executor().advance_clock(Duration::from_millis(16));
            desk.frames(1);
        }
    };
    wait(&mut desk, 60);
    let entry = ("entry", 1usize);
    let start = desk.top(entry);
    let wheel = |desk: &mut Bench, lines| {
        desk.cx.simulate_event(ScrollEvent {
            position: point(px(700.), px(400.)),
            delta: ScrollDelta::Lines(point(0., lines)),
            ..Default::default()
        });
    };
    wheel(&mut desk, 3.);
    wheel(&mut desk, 3.);
    wait(&mut desk, 2);
    let early = desk.top(entry) - start;
    assert!(early > px(0.) && early < px(80.), "{early:?}");
    wait(&mut desk, 60);
    let whole = desk.top(entry) - start;
    assert!((whole - px(120.)).abs() < px(1.), "{whole:?}");
    desk.roll(50.);
    let moved = desk.top(entry) - start - whole;
    assert!((moved - px(50.)).abs() < px(1.), "{moved:?}");
    let start = desk.top(entry);
    wheel(&mut desk, 3000.);
    wait(&mut desk, 4);
    let top = desk.top(entry);
    assert!(top > start, "{top:?}");
    wheel(&mut desk, -3.);
    wait(&mut desk, 60);
    let back = top - desk.top(entry);
    assert!((back - px(60.)).abs() < px(1.), "{back:?}");
}

#[gpui_kit::test]
fn a_sent_reply_glides_up_and_stays_where_it_lands(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.say(Event::Text("linha\n\n".repeat(60)));
    desk.say(Event::Done);
    desk.frames(4);
    desk.cx.update(|_, cx| cx.set_reduce_motion(false));
    let wait = |desk: &mut Bench, frames: usize| {
        for _ in 0..frames {
            desk.cx.executor().advance_clock(Duration::from_millis(16));
            desk.frames(1);
        }
    };
    wait(&mut desk, 30);
    let field = desk.top(("answer", 0usize));
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.cx.simulate_keystrokes("ctrl-enter");
    let mut tops = Vec::new();
    for _ in 0..50 {
        wait(&mut desk, 1);
        tops.push(desk.top(("answer", 0usize)));
    }
    let end = *tops.last().unwrap();
    assert!(end < field - px(100.), "{field:?} {end:?}");
    let steps = tops.windows(2).map(|pair| pair[0] - pair[1]);
    let steps = steps.collect::<Vec<_>>();
    assert!(
        steps.iter().all(|step| *step < (field - end) / 3.),
        "{steps:?}"
    );
    assert!(
        steps[40..].iter().all(|step| step.abs() < px(1.)),
        "{steps:?}"
    );
    let held = desk.top(("waiting", 0usize));
    desk.cx.executor().advance_clock(Duration::from_secs(1));
    desk.frames(2);
    assert_eq!(desk.turns().last().unwrap(), "dois");
    let sent = held - desk.top(("entry", 2usize));
    assert!((px(70.)..px(80.)).contains(&sent), "{sent:?}");
}

#[gpui_kit::test]
fn each_reply_keeps_the_model_that_wrote_it(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    assert!(desk.shows("engine"));
    desk.say(Event::Text("primeira".into()));
    desk.say(Event::Done);
    let (place, session) = (desk.place(), desk.at().id());
    desk.sheet(|sheet, cx| {
        let tuning = Tuning {
            model: "two".into(),
            effort: Some(Effort::High),
            ..sheet.tuning().clone()
        };
        sheet.tune(tuning, cx);
    });
    desk.write("dois");
    desk.say(Event::Text("segunda".into()));
    desk.say(Event::Done);
    let turns = Disk::new(&room.0).turns(place, session).unwrap();
    let engines = turns.into_iter().map(|turn| turn.engine);
    let engine = |model: &str, effort| {
        Some(Engine {
            model: model.into(),
            effort,
        })
    };
    let kept = [
        None,
        engine("one", None),
        None,
        engine("two", Some(Effort::High)),
    ];
    assert_eq!(engines.collect::<Vec<_>>(), kept);
}

impl Bench<'_> {
    fn work(&mut self, said: &str) {
        self.say(Event::Text(format!("\n\n{said}")));
        self.say(Event::Step(Step::Run("Listar".into())));
        self.frames(2);
    }
}

#[gpui_kit::test]
fn what_was_said_between_tools_folds_when_the_reply_ends(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    let aside = ("aside", 1usize);
    desk.write("um");
    desk.work("Vou ver.");
    desk.work("Achei.");
    desk.say(Event::Text("\n\nPronto.".into()));
    assert!(!desk.shows(aside));
    let tall = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(("entry", 1usize)).bounds().size.height
        })
    };
    let whole = tall(&mut desk);
    desk.say(Event::Done);
    assert!(desk.shows(aside));
    let folded = tall(&mut desk);
    assert!(folded < whole, "{folded:?} {whole:?}");
    desk.click(aside);
    let opened = tall(&mut desk);
    assert!(opened > folded, "{opened:?} {folded:?}");
    desk.click(aside);
    assert_eq!(tall(&mut desk), folded);

    let spot = desk.at();
    let mut desk = open(&room, desk.cx);
    desk.visit(spot);
    assert!(desk.shows(aside));
}

#[gpui_kit::test]
fn a_reply_folds_even_when_another_text_goes_next(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    desk.work("Vou ver.");
    desk.click(("answer", 0usize));
    desk.cx.simulate_input("dois");
    desk.send();
    desk.say(Event::Text("\n\nPronto.".into()));
    assert!(!desk.shows(("aside", 1usize)));
    desk.say(Event::Done);
    assert_eq!(desk.sent().len(), 2);
    assert!(desk.shows(("aside", 1usize)));
}

#[gpui_kit::test]
fn the_page_stays_in_place_when_a_reply_folds(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = open(&room, cx);
    desk.write("um");
    for _ in 0..12 {
        desk.work("Vou ver uma coisa e já volto.");
    }
    desk.say(Event::Text(format!("\n\n{}", "linha\n\n".repeat(60))));
    desk.frames(4);
    desk.roll(300.);
    let end = |desk: &mut Bench| {
        desk.cx.update(|window, cx| {
            window.render_frame(cx);
            window.find(("entry", 1usize)).bounds().bottom()
        })
    };
    let before = end(&mut desk);
    desk.say(Event::Done);
    desk.frames(3);
    assert!(desk.top(("aside", 1usize)) < px(0.));
    let after = end(&mut desk);
    assert!((after - before).abs() < px(1.), "{before:?} {after:?}");
}

fn opened(room: &Room, cx: &mut TestAppContext) -> WindowBounds {
    let (disk, kept) = (Disk::new(&room.0), Disk::new(&room.0).frame());
    cx.update(|cx| {
        gpui_kit::init(cx);
        shell::open(kept, cx, |window, cx| {
            let desktop = Desktop {
                crew: Crew::new(Rc::new(Fake(Rc::default(), "fake")), Vec::new()),
                store: Rc::new(disk),
                home: PathBuf::new(),
            };
            Desk::new(desktop, None, window, cx)
        });
    });
    cx.run_until_parked();
    let window = cx.windows()[0];
    window
        .update(cx, |_, window, _| window.window_bounds())
        .unwrap()
}

fn kept(area: Area, screen: Option<Uuid>, maximized: bool) -> Room {
    let room = Room::new();
    let frame = Frame {
        area,
        maximized,
        screen,
    };
    Disk::new(&room.0).save_frame(&frame).unwrap();
    room
}

const MOVED: Area = Area {
    x: 40.,
    y: 60.,
    width: 900.,
    height: 700.,
};

#[gpui_kit::test]
fn the_first_window_opens_centered_and_inside_the_screen(cx: &mut TestAppContext) {
    let bounds = Bounds::new(point(px(320.), px(110.)), size(px(1280.), px(860.)));
    assert_eq!(opened(&Room::new(), cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn the_window_opens_where_it_was_left(cx: &mut TestAppContext) {
    let screen = cx.update(|cx| cx.primary_display().unwrap().uuid().unwrap());
    let room = kept(MOVED, Some(screen), false);
    let bounds = Bounds::new(point(px(40.), px(60.)), size(px(900.), px(700.)));
    assert_eq!(opened(&room, cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn a_window_left_on_a_screen_that_is_gone_opens_as_the_first(cx: &mut TestAppContext) {
    let room = kept(MOVED, Some(Uuid::now_v7()), true);
    let bounds = Bounds::new(point(px(320.), px(110.)), size(px(1280.), px(860.)));
    assert_eq!(opened(&room, cx), WindowBounds::Windowed(bounds));
}

#[gpui_kit::test]
fn the_window_keeps_its_size_once_it_rests(cx: &mut TestAppContext) {
    let room = Room::new();
    let desk = open(&room, cx);
    desk.cx.simulate_resize(size(px(1000.), px(640.)));
    desk.cx.simulate_resize(size(px(1010.), px(650.)));
    assert_eq!(Disk::new(&room.0).frame(), None);
    desk.cx.executor().advance_clock(Duration::from_secs(1));
    desk.cx.run_until_parked();
    let frame = Disk::new(&room.0).frame().unwrap();
    assert_eq!((frame.area.width, frame.area.height), (1010., 650.));
    assert!(!frame.maximized);
}

struct Shop {
    way: Way,
    got: Result<PathBuf, Slip>,
    applied: Arc<AtomicUsize>,
}

impl Shop {
    fn new(way: Way) -> Self {
        Self {
            way,
            got: Ok("pacote".into()),
            applied: Arc::default(),
        }
    }
}

impl Supply for Shop {
    fn way(&self) -> Way {
        self.way
    }

    fn releases(&self) -> Vec<Release> {
        let release = |version, new: &str| Release {
            version,
            page: "https://example.com".into(),
            notes: Notes {
                new: vec![new.into()],
                fixed: Vec::new(),
            },
            assets: vec![Asset {
                name: "pacote".into(),
                url: String::new(),
                size: 1,
                digest: None,
            }],
        };
        vec![
            release(Version(0, 2, 0), "Da 0.2"),
            release(Version(0, 10, 0), "Da 0.10"),
        ]
    }

    fn fetch(&self, _: &Asset, _: &dyn Fn(u64), _: &AtomicBool) -> Result<PathBuf, Slip> {
        self.got.clone()
    }

    fn apply(&self, _: &Path) -> Result<(), Slip> {
        self.applied.fetch_add(1, Ordering::Relaxed);
        Err(Slip::Apply)
    }

    fn sweep(&self) {}
}

fn stocked<'a>(room: &Room, shop: Shop, now: &str, cx: &'a mut TestAppContext) -> Bench<'a> {
    let store = Rc::new(Disk::new(&room.0));
    cx.update(|cx| Upkeep::install(Arc::new(shop), store, now, cx));
    let bench = open(room, cx);
    bench.cx.run_until_parked();
    bench
}

fn state(bench: &mut Bench) -> State {
    let held = bench.cx.update(|_, cx| Upkeep::held(cx).unwrap());
    held.read_with(bench.cx, |upkeep, _| upkeep.state.clone())
}

#[gpui_kit::test]
fn a_new_version_is_offered_until_put_off(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = stocked(&room, Shop::new(Way::Own("pacote")), "0.2.0", cx);
    assert_eq!(state(&mut desk), State::Fresh);
    assert!(desk.shows("update-pull"));
    desk.click("update-later");
    assert!(!desk.shows("update-pull"));
    let marks = Disk::new(&room.0).marks();
    assert_eq!(marks.ran, Some(Version(0, 2, 0)));
    assert_eq!(marks.later, Some(Version(0, 10, 0)));
    desk.click("persona");
    desk.click("update-show");
    assert!(desk.shows("update-pull"));
}

#[gpui_kit::test]
fn a_version_put_off_stays_quiet_next_time(cx: &mut TestAppContext) {
    let room = Room::new();
    let marks = Marks {
        ran: Some(Version(0, 2, 0)),
        later: Some(Version(0, 10, 0)),
    };
    Disk::new(&room.0).save_marks(&marks).unwrap();
    let mut desk = stocked(&room, Shop::new(Way::Own("pacote")), "0.2.0", cx);
    assert!(!desk.shows("update-pull"));
}

#[gpui_kit::test]
fn the_newest_version_has_nothing_to_offer(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = stocked(&room, Shop::new(Way::Page), "0.10.0", cx);
    assert_eq!(state(&mut desk), State::Idle);
    assert!(!desk.shows("update-page"));
    assert!(!desk.shows("update-read"));
}

#[gpui_kit::test]
fn each_way_of_installing_updates_its_own_way(cx: &mut TestAppContext) {
    let room = Room::new();
    let mut desk = stocked(
        &room,
        Shop::new(Way::Command("scoop update about")),
        "0.2.0",
        cx,
    );
    assert!(!desk.shows("update-pull"));
    desk.click("update-copy");
    let copied = desk.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("scoop update about"));
}

#[gpui_kit::test]
fn a_download_ends_in_the_swap_and_a_failure_can_be_tried_again(cx: &mut TestAppContext) {
    let (room, shop) = (Room::new(), Shop::new(Way::Own("pacote")));
    let applied = shop.applied.clone();
    let mut desk = stocked(&room, shop, "0.2.0", cx);
    desk.click("update-pull");
    assert_eq!(state(&mut desk), State::Fail(Slip::Apply));
    assert_eq!(applied.load(Ordering::Relaxed), 1);
    desk.click("update-pull");
    assert_eq!(applied.load(Ordering::Relaxed), 2);
}

#[gpui_kit::test]
fn a_download_that_fails_swaps_nothing(cx: &mut TestAppContext) {
    let (room, mut shop) = (Room::new(), Shop::new(Way::Own("pacote")));
    shop.got = Err(Slip::Digest);
    let applied = shop.applied.clone();
    let mut desk = stocked(&room, shop, "0.2.0", cx);
    desk.click("update-pull");
    assert_eq!(state(&mut desk), State::Fail(Slip::Digest));
    assert_eq!(applied.load(Ordering::Relaxed), 0);
}

#[gpui_kit::test]
fn an_agent_at_work_is_never_cut_by_the_update(cx: &mut TestAppContext) {
    let (room, shop) = (Room::new(), Shop::new(Way::Own("pacote")));
    let applied = shop.applied.clone();
    let mut desk = stocked(&room, shop, "0.2.0", cx);
    desk.write("trabalha");
    desk.click("update-pull");
    assert_eq!(state(&mut desk), State::Ready("pacote".into()));
    desk.click("update-swap");
    assert_eq!(applied.load(Ordering::Relaxed), 0);
    desk.click("ok");
    assert_eq!(applied.load(Ordering::Relaxed), 1);
}

#[gpui_kit::test]
fn what_changed_shows_once_after_the_update(cx: &mut TestAppContext) {
    let room = Room::new();
    let marks = Marks {
        ran: Some(Version(0, 2, 0)),
        later: None,
    };
    Disk::new(&room.0).save_marks(&marks).unwrap();
    let mut desk = stocked(&room, Shop::new(Way::Page), "0.10.0", cx);
    assert!(desk.shows("update-read"));
    assert_eq!(Disk::new(&room.0).marks().ran, Some(Version(0, 2, 0)));
    desk.click("update-read");
    assert!(!desk.shows("update-read"));
    assert_eq!(Disk::new(&room.0).marks().ran, Some(Version(0, 10, 0)));
}
