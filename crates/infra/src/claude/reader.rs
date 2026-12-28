use std::collections::HashMap;
use std::path::Path;

use about_core::agent::{Ask, Call, End, Event, Kind, News, Step};
use serde_json::Value;

use crate::pipe::Script;
use crate::tools::{self, Served};

use super::wire::{self, Block, Delta, Line, Message, Request, Stream, System};

const AGENT: &str = "local_agent";
const INNER: [&str; 6] = [
    "ToolSearch",
    "TodoWrite",
    "TaskCreate",
    "TaskUpdate",
    "TaskList",
    "TaskGet",
];
const LOST: [&str; 2] = ["No conversation found", "No message found"];
const FULL: &str = "Prompt is too long";

#[derive(Default)]
pub struct Reader {
    spoke: bool,
    model: String,
    asks: HashMap<String, Pending>,
    errands: HashMap<String, String>,
    calls: HashMap<String, Value>,
    replies: Vec<Value>,
    complaints: Vec<String>,
}

struct Pending {
    input: Value,
    errand: Option<String>,
}

impl Script for Reader {
    fn read(&mut self, line: &str) -> Vec<Event> {
        Self::read(self, line)
    }

    fn replies(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.replies)
    }

    fn complain(&mut self, line: &str) -> Vec<Event> {
        self.complaints.push(line.to_owned());
        Vec::new()
    }

    fn farewell(&mut self) -> Option<String> {
        let text = std::mem::take(&mut self.complaints).join("\n");
        Some(text.trim().to_owned()).filter(|text| !text.is_empty())
    }
}

impl Reader {
    pub fn read(&mut self, line: &str) -> Vec<Event> {
        let Ok(line) = serde_json::from_str(line) else {
            return Vec::new();
        };
        match line {
            Line::StreamEvent {
                event,
                parent_tool_use_id: None,
            } => self.stream(event).into_iter().collect(),
            Line::Assistant {
                uuid,
                message,
                parent_tool_use_id: None,
            } => {
                let mark = message.speaks().then_some(Event::Mark(uuid));
                steps(message).map(Event::Step).chain(mark).collect()
            }
            Line::Assistant {
                message,
                parent_tool_use_id: Some(parent),
                ..
            } => match self.errands.get(&parent) {
                Some(errand) => steps(message)
                    .map(|step| Event::Errand(errand.clone(), News::Step(step)))
                    .collect(),
                None => Vec::new(),
            },
            Line::System(system) => self.system(system).into_iter().collect(),
            Line::ControlRequest {
                request_id,
                request:
                    Request::CanUseTool {
                        tool_name,
                        input,
                        agent_id,
                    },
            } => {
                let ask = Ask {
                    id: request_id.clone(),
                    step: step(&tool_name, &input),
                    detail: detail(&input),
                };
                let errand =
                    agent_id.filter(|agent| self.errands.values().any(|errand| errand == agent));
                let pending = Pending {
                    input,
                    errand: errand.clone(),
                };
                self.asks.insert(request_id, pending);
                vec![match errand {
                    Some(errand) => Event::Errand(errand, News::Ask(ask)),
                    None => Event::Ask(ask),
                }]
            }
            Line::ControlRequest {
                request_id,
                request: Request::McpMessage { message },
            } => self.serve(request_id, &message).into_iter().collect(),
            Line::Result {
                is_error,
                result,
                errors,
                terminal_reason,
                models,
            } => {
                self.spoke = false;
                self.asks.retain(|_, ask| ask.errand.is_some());
                let own = models
                    .iter()
                    .filter(|(name, _)| name.starts_with(&self.model));
                let room = own.map(|(_, model)| model.context_window).max();
                let room = room.filter(|room| *room > 0).map(Event::Room);
                let end = match is_error {
                    _ if terminal_reason.starts_with("aborted") => Event::Stopped,
                    true if errors.iter().any(|error| lost(error)) => Event::Lost,
                    true if result.starts_with(FULL) => Event::Full,
                    true if result.is_empty() => Event::Failed(errors.join("\n")),
                    true => Event::Failed(result),
                    false => Event::Done,
                };
                room.into_iter().chain([end]).collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn take(&mut self, ask: &str) -> Option<Value> {
        self.asks.remove(ask).map(|ask| ask.input)
    }

    pub fn start(&mut self) {
        self.replies.push(wire::start());
    }

    pub fn tell(&mut self, call: &str, text: &str) -> Option<Value> {
        let rpc = self.calls.remove(call)?;
        Some(wire::result(call, &rpc, tools::said(text)))
    }

    fn system(&mut self, system: System) -> Option<Event> {
        match system {
            System::Init => Some(Event::Woke),
            System::TaskStarted {
                task_id,
                tool_use_id,
                description,
                task_type,
                is_backgrounded: true,
            } => {
                let kind = match task_type.as_str() {
                    AGENT => Kind::Agent,
                    _ => Kind::Process,
                };
                let parent = match tool_use_id.is_empty() {
                    true => task_id.clone(),
                    false => tool_use_id,
                };
                self.errands.insert(parent, task_id.clone());
                Some(Event::Errand(task_id, News::Began(kind, description)))
            }
            System::TaskNotification {
                task_id,
                status,
                summary,
            } if self.errands.values().any(|errand| *errand == task_id) => {
                self.asks
                    .retain(|_, ask| ask.errand.as_ref() != Some(&task_id));
                let end = match status.as_str() {
                    "completed" => End::Done(summary),
                    "stopped" => End::Stopped,
                    _ => End::Failed(summary),
                };
                Some(Event::Errand(task_id, News::Ended(end)))
            }
            _ => None,
        }
    }

    fn serve(&mut self, id: String, message: &Value) -> Option<Event> {
        let rpc = &message["id"];
        match tools::serve(message) {
            Served::Result(result) => {
                self.replies.push(wire::result(&id, rpc, result));
                None
            }
            Served::Call(tool) => {
                self.calls.insert(id.clone(), rpc.clone());
                Some(Event::Call(Call { id, tool }))
            }
        }
    }

    fn stream(&mut self, event: Stream) -> Option<Event> {
        match event {
            Stream::MessageStart { message } => {
                self.model = message.model;
                None
            }
            Stream::MessageDelta { usage } => Some(usage.total())
                .filter(|used| *used > 0)
                .map(Event::Used),
            Stream::ContentBlockStart {
                content_block: Block::Text { .. },
            } if self.spoke => Some(Event::Text("\n\n".to_owned())),
            Stream::ContentBlockDelta {
                delta: Delta::TextDelta { text },
            } => {
                self.spoke = true;
                Some(Event::Text(text))
            }
            _ => None,
        }
    }
}

fn lost(error: &str) -> bool {
    LOST.iter().any(|lost| error.contains(lost))
}

fn steps(message: Message) -> impl Iterator<Item = Step> {
    message.content.into_iter().filter_map(|block| match block {
        Block::ToolUse { name, input } => Some(step(&name, &input)),
        _ => None,
    })
}

pub fn step(tool: &str, input: &Value) -> Step {
    match tool {
        "Read" => Step::Read(file(input)),
        "Edit" | "Write" | "NotebookEdit" => Step::Edit(file(input)),
        "Bash" => Step::Run(field(input, "description")),
        "ExitPlanMode" => Step::Plan,
        wire::PEERS => Step::Peers,
        wire::PROPOSE => Step::Propose(field(input, "name")),
        "Grep" | "Glob" => Step::Search(field(input, "pattern")),
        "WebSearch" => Step::Web(field(input, "query")),
        "WebFetch" => Step::Web(site(&field(input, "url"))),
        "Agent" | "Task" => Step::Delegate(field(input, "description")),
        _ if INNER.contains(&tool) => Step::Other(String::new()),
        other => match other
            .strip_prefix("mcp__")
            .and_then(|rest| rest.split_once("__"))
        {
            Some((server, tool)) => Step::Connector {
                server: server.to_owned(),
                tool: tool.to_owned(),
            },
            None => Step::Other(other.to_owned()),
        },
    }
}

fn site(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = rest.split('/').next().unwrap_or(rest);
    host.trim_start_matches("www.").to_owned()
}

fn detail(input: &Value) -> String {
    [
        "plan",
        "command",
        "file_path",
        "notebook_path",
        "path",
        "url",
        "pattern",
    ]
    .into_iter()
    .map(|key| field(input, key))
    .find(|value| !value.is_empty())
    .unwrap_or_default()
}

fn file(input: &Value) -> String {
    let path = detail(input);
    Path::new(&path)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or(path)
}

fn field(input: &Value, key: &str) -> String {
    input[key].as_str().unwrap_or_default().to_owned()
}
