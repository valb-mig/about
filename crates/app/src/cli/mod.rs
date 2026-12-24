mod args;
mod caller;
mod json;
mod mcp;
mod roster;
mod send;
mod text;

use std::io::{self, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use about_core::agent::Crew;
use about_core::store::Store as _;
use about_infra::bridge;
use about_infra::disk::Disk;
use clap::Parser as _;

use args::{Args, Task};

const BUSY: u8 = 3;

pub enum Next {
    Open(Option<PathBuf>),
    Exit(ExitCode),
}

pub fn run(disk: &Disk, crew: &Crew) -> Next {
    let args = Args::parse();
    if let Some(path) = &args.bridge {
        let bridged = bridge(path).is_ok();
        return Next::Exit(if bridged {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    if args.quit {
        return Next::Exit(match disk.quit(args.force) {
            Ok(None) => ExitCode::SUCCESS,
            Ok(Some(why)) => {
                eprintln!("about: {why}");
                ExitCode::from(BUSY)
            }
            Err(why) => {
                eprintln!("about: {why}");
                ExitCode::FAILURE
            }
        });
    }
    let json = args.json;
    let said = match args.task() {
        Ok(Task::Open(folder)) => return Next::Open(folder),
        Ok(Task::Serve) => mcp::serve(disk, crew)
            .map(|()| String::new())
            .map_err(|error| error.to_string()),
        Ok(task) => answer(disk, crew, task, json),
        Err(why) => Err(why),
    };
    Next::Exit(match said {
        Ok(text) => {
            io::stdout().write_all(text.as_bytes()).ok();
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("about: {why}");
            ExitCode::FAILURE
        }
    })
}

fn answer(disk: &Disk, crew: &Crew, task: Task, json: bool) -> Result<String, String> {
    let (value, text) = match task {
        Task::Open(_) | Task::Serve => return Ok(String::new()),
        Task::Send(mail) => return send::send(disk, crew, mail, json),
        Task::Threads => {
            let rows = roster::threads(disk)?;
            (json::threads(&rows), text::threads(&rows))
        }
        Task::Sessions(thread) => {
            let heads = roster::sessions(disk, roster::thread(disk, thread)?)?;
            (json::sessions(thread, &heads), text::sessions(&heads))
        }
        Task::Talk(thread, session) => {
            let (place, head) = roster::session(disk, thread, session)?;
            let turns = disk.turns(place, head.id);
            let turns = turns.map_err(|loss| loss.to_string())?;
            let value = json::talk(thread, session, &head, &turns);
            (value, text::talk(&head, &turns, crew))
        }
    };
    Ok(if json { format!("{value}\n") } else { text })
}
