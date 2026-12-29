use std::env::temp_dir;
use std::fs;
use std::io::Write as _;
use std::path::PathBuf;

use about_core::agent::{Effort, Mode, Step, Tuning};
use about_core::context::{Context, Known, Proposal};
use about_core::frame::{Area, Frame};
use about_core::profile::Profile;
use about_core::session::{Head, Link, Origin, Queued, Trunk, Turn, Voice};
use about_core::store::{Place, Store};
use about_core::thread::Thread;
use about_core::tone::Tone;
use about_core::update::{Marks, Version};
use about_infra::disk::Disk;
use uuid::Uuid;

struct Room(PathBuf);

impl Room {
    fn new() -> Self {
        Self(temp_dir().join(format!("about-disk-{}", Uuid::now_v7())))
    }

    fn disk(&self) -> Disk {
        Disk::new(&self.0)
    }

    fn log(&self, place: Place, session: Uuid) -> PathBuf {
        self.0
            .join("profiles")
            .join(place.profile.to_string())
            .join("threads")
            .join(place.thread.to_string())
            .join("sessions")
            .join(session.to_string())
            .join("log.jsonl")
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}

fn place() -> Place {
    Place {
        profile: Uuid::now_v7(),
        thread: Uuid::now_v7(),
    }
}

fn turn(voice: Voice, text: &str) -> Turn {
    Turn::new(Uuid::now_v7(), voice, text.into())
}

#[test]
fn an_empty_disk_has_nothing() {
    let room = Room::new();
    assert!(room.disk().profiles().unwrap().is_empty());
    assert!(
        room.disk()
            .turns(place(), Uuid::now_v7())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn everything_comes_back_as_it_was() {
    let room = Room::new();
    let mut profile = Profile::new("Desenvolvimento", 1);
    profile.inherit = true;
    profile.tuning = Some(Tuning {
        agent: "outro".into(),
        model: "opus".into(),
        effort: Some(Effort::Extra),
        mode: Mode::Edit,
    });
    profile.manner = "Fale de arquitetura.\n".into();
    let mut thread = Thread::new("Loja de café");
    thread.attached.push("/tmp".into());
    thread.caller = Some("kitty".into());
    let folder = thread.fold("Pagamento");
    let place = Place {
        profile: profile.id,
        thread: thread.id,
    };
    let mut head = Head::new(Some(folder));
    head.tuning.clone_from(&profile.tuning);
    head.attached.push("/etc/hostname".into());
    head.hidden.push("/tmp/citada.png".into());
    head.warned = true;
    head.contexts.push(folder);
    head.left.push(folder);
    head.queue = vec![
        Queued {
            text: "depois\n\"disso\"".into(),
            topic: folder,
        },
        Queued {
            text: "outro".into(),
            topic: Uuid::now_v7(),
        },
    ];
    let link = Link {
        agent: "outro".into(),
        id: "ses_1".into(),
    };
    head.link = Some(link.clone());
    head.seed = Some(Link {
        agent: "outro".into(),
        id: "original".into(),
    });
    head.origin = Some(Origin {
        session: folder,
        topic: folder,
        passage: "uma conferência\npor minuto".into(),
        link: Some(link.clone()),
    });
    head.trunk = Some(Trunk {
        session: folder,
        title: "Pix".into(),
        turns: 2,
        mark: Some("u1".into()),
    });
    head.known.push(Known {
        id: folder,
        mark: u64::MAX,
    });
    let mut turns = [
        turn(Voice::User, "Pix:\n\"já\" ❤️"),
        turn(Voice::Agent, "ok"),
    ];
    turns[1].agent = Some("outro".into());
    turns[1].cuts = vec![1];
    turns[1].mark = Some("u1".into());
    turns[1].tools = vec![
        Step::Read("a.md".into()),
        Step::Peers,
        Step::Connector {
            server: "mocha".into(),
            tool: "ver_tela".into(),
        },
        Step::Other("Skill".into()),
    ];
    turns.iter().for_each(|turn| head.note(turn));

    let disk = room.disk();
    disk.save_profile(&profile).unwrap();
    disk.save_current(profile.id).unwrap();
    disk.save_zoom(120).unwrap();
    disk.save_tone(Tone::Dark).unwrap();
    disk.save_glass(30).unwrap();
    assert_eq!(disk.frame(), None);
    let frame = Frame {
        area: Area {
            x: -1800.5,
            y: 40.,
            width: 1000.,
            height: 700.,
        },
        maximized: true,
        screen: Some(Uuid::now_v7()),
    };
    disk.save_frame(&frame).unwrap();
    assert_eq!(disk.marks(), Marks::default());
    let marks = Marks {
        ran: Some(Version(0, 1, 7)),
        later: Some(Version(0, 2, 0)),
    };
    disk.save_marks(&marks).unwrap();
    let tuning = head.tuning.clone().unwrap();
    disk.save_room(&tuning, 200).unwrap();
    disk.save_thread(profile.id, &thread).unwrap();
    disk.save_session(place, &head).unwrap();
    disk.append(place, head.id, &turns[..1]).unwrap();
    disk.append(place, head.id, &turns[1..]).unwrap();

    let disk = room.disk();
    assert_eq!(disk.profiles().unwrap(), [profile.clone()]);
    assert_eq!(disk.current(), Some(profile.id));
    assert_eq!(disk.zoom(), Some(120));
    assert_eq!(disk.tone(), Tone::Dark);
    assert_eq!(disk.glass(), Some(30));
    assert_eq!(disk.frame(), Some(frame));
    assert_eq!(disk.marks(), marks);
    assert_eq!(disk.room(&tuning), Some(200));
    let other = Tuning {
        model: "outro".into(),
        ..tuning
    };
    assert_eq!(disk.room(&other), None);
    assert_eq!(disk.threads(profile.id).unwrap(), [thread]);
    assert_eq!(disk.sessions(place).unwrap(), [head.clone()]);
    assert_eq!(disk.turns(place, head.id).unwrap(), turns);
}

#[test]
fn a_torn_line_costs_only_itself() {
    let room = Room::new();
    let (place, session) = (place(), Uuid::now_v7());
    let disk = room.disk();
    disk.append(place, session, &[turn(Voice::User, "um")])
        .unwrap();
    fs::OpenOptions::new()
        .append(true)
        .open(room.log(place, session))
        .unwrap()
        .write_all(b"{\"voice\":\"agent\",\"te")
        .unwrap();
    disk.append(place, session, &[turn(Voice::User, "dois")])
        .unwrap();
    let texts = disk
        .turns(place, session)
        .unwrap()
        .into_iter()
        .map(|turn| turn.text)
        .collect::<Vec<_>>();
    assert_eq!(texts, ["um", "dois"]);
}

#[test]
fn a_discarded_session_goes_to_the_trash() {
    let room = Room::new();
    let place = place();
    let head = Head::new(None);
    let disk = room.disk();
    disk.save_session(place, &head).unwrap();
    disk.discard_session(place, head.id).unwrap();
    assert!(disk.sessions(place).unwrap().is_empty());
    assert!(
        room.0
            .join("trash")
            .join(head.id.to_string())
            .join("session.toml")
            .is_file()
    );
}

#[test]
fn a_broken_file_does_not_hide_the_others() {
    let room = Room::new();
    let profile = Uuid::now_v7();
    let good = Thread::new("boa");
    let bad = Thread::new("ruim");
    let disk = room.disk();
    disk.save_thread(profile, &good).unwrap();
    disk.save_thread(profile, &bad).unwrap();
    let path = room
        .0
        .join("profiles")
        .join(profile.to_string())
        .join("threads");
    fs::write(path.join(bad.id.to_string()).join("thread.toml"), "name = ").unwrap();
    assert_eq!(disk.threads(profile).unwrap(), [good]);
}

#[test]
fn a_draft_stays_until_it_is_emptied() {
    let room = Room::new();
    let (place, session) = (place(), Uuid::now_v7());
    let disk = room.disk();
    assert_eq!(disk.draft(place, session, None), "");
    disk.save_draft(place, session, None, "metade\n de uma ideia ")
        .unwrap();
    assert_eq!(
        room.disk().draft(place, session, None),
        "metade\n de uma ideia "
    );
    disk.save_draft(place, session, None, "").unwrap();
    disk.save_draft(place, session, None, "").unwrap();
    assert_eq!(disk.draft(place, session, None), "");
}

#[test]
fn each_topic_keeps_its_own_draft() {
    let room = Room::new();
    let (place, session, topic) = (place(), Uuid::now_v7(), Uuid::now_v7());
    let disk = room.disk();
    disk.save_draft(place, session, Some(topic), "resposta")
        .unwrap();
    assert_eq!(disk.draft(place, session, None), "");
    assert_eq!(disk.draft(place, session, Some(topic)), "resposta");
}

#[test]
fn a_log_from_before_topics_opens_one_per_question() {
    let room = Room::new();
    let (place, session) = (place(), Uuid::now_v7());
    let path = room.log(place, session);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let line = |voice: &str| format!("{{\"voice\":\"{voice}\",\"text\":\"a\"}}\n");
    let log = [line("user"), line("agent"), line("user"), line("agent")].concat();
    fs::write(path, log).unwrap();
    let turns = room.disk().turns(place, session).unwrap();
    assert_eq!(turns[0].topic, turns[1].topic);
    assert_ne!(turns[1].topic, turns[2].topic);
    assert_eq!(turns[2].topic, turns[3].topic);
    assert_eq!(room.disk().turns(place, session).unwrap(), turns);
}

#[test]
fn a_context_keeps_its_text_and_what_was_proposed() {
    let room = Room::new();
    let place = place();
    let disk = room.disk();
    let mut context = Context::new("Formato em disco");
    context.proposal = Some(Proposal {
        text: "Uma linha.\n\n- item".into(),
        session: Uuid::now_v7(),
        topic: Uuid::now_v7(),
    });
    disk.save_context(place, &context).unwrap();
    assert_eq!(disk.contexts(place).unwrap(), [context.clone()]);
    context.accept(None);
    disk.save_context(place, &context).unwrap();
    assert_eq!(disk.contexts(place).unwrap(), [context.clone()]);
    disk.discard_context(place, context.id).unwrap();
    assert!(disk.contexts(place).unwrap().is_empty());
}

#[test]
fn numbers_stay_with_their_owner_and_are_never_given_again() {
    let room = Room::new();
    let disk = room.disk();
    let (home, work) = (Profile::new("Casa", 0), Profile::new("Trabalho", 1));
    disk.save_profile(&home).unwrap();
    disk.save_profile(&work).unwrap();
    let threads = ["um", "dois", "três"].map(Thread::new);
    disk.save_thread(home.id, &threads[0]).unwrap();
    disk.save_thread(work.id, &threads[1]).unwrap();
    let codes = |disk: &Disk| {
        let rows = disk.roster().unwrap().into_iter();
        rows.map(|(code, _, thread)| (code, thread.name))
            .collect::<Vec<_>>()
    };
    let own = |code: usize, name: &str| (code, name.to_owned());
    assert_eq!(codes(&disk), [own(1, "um"), own(2, "dois")]);

    let gone = Place {
        profile: work.id,
        thread: threads[1].id,
    };
    disk.discard_thread(gone).unwrap();
    disk.save_thread(home.id, &threads[2]).unwrap();
    assert_eq!(codes(&room.disk()), [own(1, "um"), own(3, "três")]);

    let place = Place {
        profile: home.id,
        thread: threads[0].id,
    };
    let heads = [Head::new(None), Head::new(None)];
    disk.save_session(place, &heads[0]).unwrap();
    assert_eq!(disk.register(place).unwrap(), [(1, heads[0].clone())]);
    disk.discard_session(place, heads[0].id).unwrap();
    disk.save_session(place, &heads[1]).unwrap();
    assert_eq!(disk.register(place).unwrap(), [(2, heads[1].clone())]);
}

#[test]
fn numbers_given_at_the_same_time_do_not_repeat() {
    let room = Room::new();
    let profile = Profile::new("Casa", 0);
    room.disk().save_profile(&profile).unwrap();
    for index in 0..20 {
        let thread = Thread::new(&index.to_string());
        room.disk().save_thread(profile.id, &thread).unwrap();
    }
    let seen = std::thread::scope(|scope| {
        let read = || {
            let rows = room.disk().roster().unwrap().into_iter();
            rows.map(|(code, _, thread)| (code, thread.id))
                .collect::<Vec<_>>()
        };
        let readers = (0..8).map(|_| scope.spawn(read)).collect::<Vec<_>>();
        let seen = readers.into_iter().map(|reader| reader.join().unwrap());
        seen.collect::<Vec<_>>()
    });
    assert!(seen.iter().all(|rows| *rows == seen[0]));
    assert!(seen[0].iter().map(|(code, _)| *code).eq(1..=20));
}

#[test]
fn what_was_written_before_agents_could_be_chosen_belongs_to_the_first() {
    let room = Room::new();
    let (place, session, talk) = (place(), Uuid::now_v7(), Uuid::now_v7());
    let log = room.log(place, session);
    fs::create_dir_all(log.parent().unwrap()).unwrap();
    let head = format!(
        "title = \"um\"\nagent = \"{talk}\"\n\n[tuning]\nmodel = \"opus\"\nmode = \"ask\"\n"
    );
    fs::write(log.with_file_name("session.toml"), head).unwrap();
    let lines = "{\"voice\":\"user\",\"text\":\"um\"}\n{\"voice\":\"agent\",\"text\":\"dois\"}\n";
    fs::write(&log, lines).unwrap();

    let head = room.disk().sessions(place).unwrap().remove(0);
    let link = Link {
        agent: "claude".into(),
        id: talk.to_string(),
    };
    assert_eq!(head.link, Some(link));
    assert_eq!(head.tuning.unwrap().agent, "claude");
    let turns = room.disk().turns(place, session).unwrap();
    let agents = turns.iter().map(|turn| turn.agent.as_deref());
    assert_eq!(agents.collect::<Vec<_>>(), [None, Some("claude")]);
    assert!(turns.iter().all(|turn| turn.engine.is_none()));
}
