use std::ffi::OsString;
use std::path::{Path, PathBuf};

use about_infra::os;
use clap::{ArgGroup, Parser};

const SERVE: &str = "mcp";

#[derive(Parser)]
#[command(
    name = "about",
    version,
    about = "Sessões de agentes de IA como documentos",
    after_help = "Sem nada, abre onde você parou. `about mcp` atende outras ferramentas por MCP.",
    group(ArgGroup::new("sent").args(["message", "what"]))
)]
pub struct Args {
    #[arg(
        value_name = "PASTA OU TEXTO",
        help = "Abre a thread da pasta, ou começa uma sessão com o texto",
        conflicts_with_all = ["list", "thread"]
    )]
    what: Option<OsString>,

    #[arg(short, long, help = "Lista as threads", conflicts_with = "thread")]
    list: bool,

    #[arg(
        short,
        long,
        value_name = "NÚMERO",
        help = "Thread: sozinha, lista as sessões dela"
    )]
    thread: Option<usize>,

    #[arg(
        short,
        long,
        value_name = "NÚMERO",
        requires = "thread",
        help = "Sessão da thread: sem mensagem, mostra a conversa"
    )]
    session: Option<usize>,

    #[arg(
        short,
        long,
        value_name = "TEXTO",
        requires = "thread",
        allow_hyphen_values = true,
        help = "Envia à sessão, ou a uma sessão nova da thread"
    )]
    message: Option<String>,

    #[arg(long, requires_all = ["session", "message"], help = "Envia num tópico novo da sessão")]
    new: bool,

    #[arg(
        long,
        value_name = "AGENTE",
        requires = "sent",
        help = "Agente que responde; sem isto, vale o da sessão ou o do perfil"
    )]
    agent: Option<String>,

    #[arg(
        long,
        value_name = "MODELO",
        requires = "sent",
        help = "Modelo do agente; sem isto, vale o da sessão ou o do perfil"
    )]
    model: Option<String>,

    #[arg(long, requires = "sent", help = "Espera a resposta e mostra")]
    wait: bool,

    #[arg(
        long,
        value_name = "NOME",
        requires = "what",
        help = "De onde vem o texto, no lugar do nome do terminal"
    )]
    from: Option<String>,

    #[arg(long, hide = true, exclusive = true)]
    pub bridge: Option<PathBuf>,

    #[arg(long, hide = true, conflicts_with_all = ["what", "list", "thread", "bridge"])]
    pub quit: bool,

    #[arg(long, hide = true, requires = "quit")]
    pub force: bool,

    #[arg(long, help = "Responde em JSON")]
    pub json: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Task {
    Open(Option<PathBuf>),
    Threads,
    Sessions(usize),
    Talk(usize, usize),
    Send(Mail),
    Serve,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Mail {
    pub to: Aim,
    pub text: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub fresh: bool,
    pub wait: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Aim {
    Thread(usize, Option<usize>),
    Caller(Option<String>),
}

impl Args {
    pub fn task(self) -> Result<Task, String> {
        if self.list {
            return Ok(Task::Threads);
        }
        let tuned = self.agent.is_some() || self.model.is_some();
        let (to, text) = match (self.thread, self.session, self.message, self.what) {
            (Some(thread), session, Some(text), _) => (Aim::Thread(thread, session), text),
            (Some(thread), Some(session), None, _) => return Ok(Task::Talk(thread, session)),
            (Some(thread), None, None, _) => return Ok(Task::Sessions(thread)),
            (None, _, _, None) => return Ok(Task::Open(None)),
            (None, _, _, Some(what)) if what == SERVE => {
                return match self.wait || tuned || self.from.is_some() {
                    true => Err(format!("{SERVE} não aceita outras opções")),
                    false => Ok(Task::Serve),
                };
            }
            (None, _, _, Some(what)) => match folder(&what)? {
                Some(_) if self.wait || tuned || self.from.is_some() => {
                    return Err("--wait, --agent, --model e --from valem só para texto".to_owned());
                }
                Some(folder) => return Ok(Task::Open(Some(folder))),
                None => {
                    let text = what.to_string_lossy().into_owned();
                    (Aim::Caller(self.from), text)
                }
            },
        };
        if text.trim().is_empty() {
            return Err("a mensagem está vazia".to_owned());
        }
        Ok(Task::Send(Mail {
            to,
            text,
            agent: self.agent.map(|agent| agent.to_lowercase()),
            model: self.model.map(|model| model.to_lowercase()),
            fresh: self.new,
            wait: self.wait,
        }))
    }
}

fn folder(what: &OsString) -> Result<Option<PathBuf>, String> {
    let path = Path::new(what);
    let shown = path.display();
    if path.is_dir() {
        let path = os::real(path);
        return path.map(Some).map_err(|error| format!("{shown}: {error}"));
    }
    let text = what.to_string_lossy();
    let text = match cfg!(windows) {
        true => text.replace('\\', "/"),
        false => text.into_owned(),
    };
    let named = ["/", "./", "../", "~"].iter();
    let named = named.clone().any(|start| text.starts_with(start))
        || text.ends_with('/')
        || path.is_absolute();
    if path.exists() || (named && !text.contains(char::is_whitespace)) {
        return Err(format!("não é uma pasta: {shown}"));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use about_infra::os;
    use clap::{CommandFactory as _, Parser as _};

    use super::{Aim, Args, Mail, Task};

    fn task(line: &[&str]) -> Result<Task, String> {
        let line = ["about"].iter().chain(line);
        let args = Args::try_parse_from(line).map_err(|error| error.to_string())?;
        args.task()
    }

    fn mail(to: Aim, text: &str) -> Mail {
        Mail {
            to,
            text: text.to_owned(),
            agent: None,
            model: None,
            fresh: false,
            wait: false,
        }
    }

    #[test]
    fn each_line_is_one_task() {
        Args::command().debug_assert();
        assert_eq!(task(&[]), Ok(Task::Open(None)));
        assert_eq!(task(&["mcp"]), Ok(Task::Serve));
        assert_eq!(task(&["-l"]), Ok(Task::Threads));
        assert_eq!(task(&["-t", "10"]), Ok(Task::Sessions(10)));
        assert_eq!(task(&["-t", "10", "-s", "1"]), Ok(Task::Talk(10, 1)));
        let sent = mail(Aim::Thread(10, Some(1)), "- Poggers");
        let line = ["-t", "10", "-s", "1", "-m", "- Poggers"];
        assert_eq!(task(&line), Ok(Task::Send(sent)));
        let sent = Mail {
            wait: true,
            ..mail(Aim::Thread(10, None), "oi")
        };
        let line = ["-t", "10", "-m", "oi", "--wait"];
        assert_eq!(task(&line), Ok(Task::Send(sent)));
        let sent = Mail {
            agent: Some("claude".into()),
            model: Some("haiku".into()),
            ..mail(Aim::Caller(None), "oi")
        };
        assert_eq!(
            task(&["oi", "--agent", "Claude", "--model", "Haiku"]),
            Ok(Task::Send(sent))
        );
    }

    #[test]
    fn a_text_is_told_from_a_folder() {
        let here = os::real(&std::env::current_dir().unwrap()).unwrap();
        assert_eq!(task(&["./"]), Ok(Task::Open(Some(here))));
        assert!(task(&["./sumiu"]).is_err());
        assert!(task(&["Cargo.toml"]).is_err());
        let sent = mail(Aim::Caller(None), "Olá mundo");
        assert_eq!(task(&["Olá mundo"]), Ok(Task::Send(sent)));
        let sent = mail(Aim::Caller(Some("ci".into())), "/plano para hoje");
        let line = ["/plano para hoje", "--from", "ci"];
        assert_eq!(task(&line), Ok(Task::Send(sent)));
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        let lines: [&[&str]; 16] = [
            &["mcp", "--wait"],
            &["-s", "1"],
            &["-m", "oi"],
            &["-t", "x"],
            &["-l", "-t", "1"],
            &["-t", "1", "oi"],
            &["-t", "1", "-m", " "],
            &["-t", "1", "--wait"],
            &["-t", "1", "-m", "oi", "--new"],
            &["./", "--wait"],
            &["./", "--model", "haiku"],
            &["./", "--agent", "claude"],
            &["-t", "1", "--model", "haiku"],
            &["--from", "ci"],
            &["--force"],
            &["-l", "--quit"],
        ];
        for line in lines {
            assert!(task(line).is_err(), "{line:?}");
        }
    }
}
