#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Write,
    Read(String),
    Edit(String),
    Run(String),
    Search,
    Plan,
    Peers,
    Propose(String),
    Web,
    Delegate(String),
    Other(String),
}
