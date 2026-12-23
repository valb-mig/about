use std::rc::Rc;

use about_core::agent::Crew;

use crate::claude::Claude;

pub fn crew() -> Crew {
    Crew::new(Rc::new(Claude), Vec::new())
}
