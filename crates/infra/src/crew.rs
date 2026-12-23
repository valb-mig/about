use std::rc::Rc;

use about_core::agent::{Agent, Crew};

use crate::claude::Claude;
use crate::opencode::OpenCode;

pub fn crew() -> Crew {
    let others = OpenCode::installed().map(|agent| Rc::new(agent) as Rc<dyn Agent>);
    Crew::new(Rc::new(Claude), others.into_iter().collect())
}
