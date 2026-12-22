#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Write,
    Read(String),
    Edit(String),
    Run(String),
    Search(String),
    Plan,
    Peers,
    Propose(String),
    Web(String),
    Connector { server: String, tool: String },
    Delegate(String),
    Other(String),
}

impl Step {
    pub fn tool(&self) -> bool {
        match self {
            Self::Write | Self::Plan => false,
            Self::Other(name) => !name.is_empty(),
            _ => true,
        }
    }
}
