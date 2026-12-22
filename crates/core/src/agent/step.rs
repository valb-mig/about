#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Write,
    Read(String),
    Edit(String),
    Run(String),
    Search,
    Plan,
    Web,
    Delegate(String),
    Other(String),
}
