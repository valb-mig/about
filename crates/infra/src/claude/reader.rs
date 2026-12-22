use std::collections::HashMap;
use std::path::Path;

use about_core::agent::{Ask, Event, Step};
use serde_json::Value;

use super::wire::{Block, Delta, Line, Request, Stream};

const LOST: &str = "No conversation found";

#[derive(Default)]
pub struct Reader {
    spoke: bool,
    asks: HashMap<String, Value>,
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
                message,
                parent_tool_use_id: None,
            } => message
                .content
                .into_iter()
                .filter_map(|block| match block {
                    Block::ToolUse { name, input } => Some(Event::Step(step(&name, &input))),
                    _ => None,
                })
                .collect(),
            Line::ControlRequest {
                request_id,
                request: Request::CanUseTool { tool_name, input },
            } => {
                let ask = Ask {
                    id: request_id.clone(),
                    step: step(&tool_name, &input),
                    detail: detail(&input),
                };
                self.asks.insert(request_id, input);
                vec![Event::Ask(ask)]
            }
            Line::Result {
                is_error,
                result,
                errors,
                terminal_reason,
            } => {
                self.spoke = false;
                self.asks.clear();
                vec![match is_error {
                    _ if terminal_reason.starts_with("aborted") => Event::Stopped,
                    true if errors.iter().any(|error| error.contains(LOST)) => Event::Lost,
                    true if result.is_empty() => Event::Failed(errors.join("\n")),
                    true => Event::Failed(result),
                    false => Event::Done,
                }]
            }
            _ => Vec::new(),
        }
    }

    pub fn take(&mut self, ask: &str) -> Option<Value> {
        self.asks.remove(ask)
    }

    fn stream(&mut self, event: Stream) -> Option<Event> {
        match event {
            Stream::ContentBlockStart {
                content_block: Block::Text {},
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

fn step(tool: &str, input: &Value) -> Step {
    match tool {
        "Read" => Step::Read(file(input)),
        "Edit" | "Write" | "NotebookEdit" => Step::Edit(file(input)),
        "Bash" => Step::Run(field(input, "description")),
        "ExitPlanMode" => Step::Plan,
        "Grep" | "Glob" => Step::Search,
        "WebSearch" | "WebFetch" => Step::Web,
        "Agent" | "Task" => Step::Delegate(field(input, "description")),
        other => Step::Other(other.to_owned()),
    }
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
