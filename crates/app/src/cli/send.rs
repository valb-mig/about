use std::env;
use std::io;
use std::process::{Command, Stdio};

use about_core::agent::Crew;
use about_core::post::{Echo, Post, Target};
use about_infra::disk::{Disk, Line};

use super::args::{Aim, Mail};
use super::{caller, json, roster};

pub const SILENT: &str = "o about fechou antes de responder";

pub struct Sent {
    pub codes: Option<(usize, usize)>,
    pub line: Line,
}

pub fn send(disk: &Disk, crew: &Crew, mail: Mail, json: bool) -> Result<String, String> {
    let wait = mail.wait;
    let Sent { codes, line } = post(disk, crew, mail)?;
    let note = codes.map_or("Enviado.".to_owned(), |(thread, session)| {
        format!("Enviado para a thread {thread}, sessão {session}.")
    });
    match (wait, json) {
        (true, _) => eprintln!("{note}"),
        (false, true) => return Ok(format!("{}\n", json::sent(codes, None))),
        (false, false) => return Ok(format!("{note}\n")),
    }
    for echo in line {
        match echo {
            Echo::Sent(..) => {}
            Echo::Asking => eprintln!("O agente espera a sua permissão, no about."),
            Echo::Answer(text) if json => {
                return Ok(format!("{}\n", json::sent(codes, Some(&text))));
            }
            Echo::Answer(text) => return Ok(format!("{text}\n")),
            Echo::Lost(why) => return Err(why),
        }
    }
    Err(SILENT.to_owned())
}

pub fn post(disk: &Disk, crew: &Crew, mail: Mail) -> Result<Sent, String> {
    check(crew, &mail)?;
    let post = Post {
        to: aim(disk, mail.to)?,
        text: mail.text,
        agent: mail.agent,
        model: mail.model,
        fresh: mail.fresh,
        wait: mail.wait,
    };
    let line = disk.post(&post, wake);
    let mut line = line.map_err(|error| error.to_string())?;
    match line.next() {
        Some(Echo::Sent(place, session)) => Ok(Sent {
            codes: roster::codes(disk, place, session),
            line,
        }),
        Some(Echo::Lost(why)) => Err(why),
        _ => Err(SILENT.to_owned()),
    }
}

fn check(crew: &Crew, mail: &Mail) -> Result<(), String> {
    let (agent, model) = (mail.agent.as_deref(), mail.model.as_deref());
    let tries = crew.all().map(|item| {
        let own = crew.swap(&crew.fit(None), item.face().id);
        crew.adjust(&own, agent, model).map(|_| ())
    });
    let tried = tries.reduce(|first, next| first.or_else(|why| next.map_err(|_| why)));
    tried.unwrap_or(Ok(())).map_err(|why| why.to_string())
}

fn aim(disk: &Disk, aim: Aim) -> Result<Target, String> {
    Ok(match aim {
        Aim::Thread(thread, None) => Target::Thread(roster::thread(disk, thread)?),
        Aim::Thread(thread, Some(session)) => {
            let (place, head) = roster::session(disk, thread, session)?;
            Target::Session(place, head.id)
        }
        Aim::Caller(name) => Target::Caller(name.unwrap_or_else(caller::name)),
    })
}

fn wake() -> io::Result<()> {
    let mut command = Command::new("setsid");
    command.arg("-f").arg(env::current_exe()?);
    let quiet = command.stdin(Stdio::null()).stdout(Stdio::null());
    quiet.stderr(Stdio::null()).status().map(|_| ())
}
